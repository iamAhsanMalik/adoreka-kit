//! Accessible RSX controls for `audio_player` primitives with native `<audio>` playback sync.

use dioxus::prelude::*;

use super::context::{
    AudioPlayerContext, AudioTrack, RepeatMode, ended_next_track, use_audio_player,
};
use crate::core::sanitize::sanitize_resource_url;
use crate::core::{aria_bool, use_unique_id};

#[cfg(target_arch = "wasm32")]
fn audio_element_by_id(id: &str) -> Option<web_sys::HtmlAudioElement> {
    use wasm_bindgen::JsCast;
    web_sys::window()?.document()?.get_element_by_id(id)?.dyn_into().ok()
}

#[cfg(target_arch = "wasm32")]
fn catch_play_rejection(
    res: Result<js_sys::Promise, wasm_bindgen::JsValue>,
    mut playing: Signal<bool>,
) {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use wasm_bindgen::JsValue;
    use wasm_bindgen::closure::Closure;

    type PendingEntry = (Rc<Cell<bool>>, Closure<dyn FnMut(JsValue)>, Closure<dyn FnMut(JsValue)>);
    thread_local! {
        static PENDING: RefCell<Vec<PendingEntry>> = const { RefCell::new(Vec::new()) };
    }
    let _ = PENDING
        .with(|cell| cell.try_borrow_mut().map(|mut list| list.retain(|(done, _, _)| !done.get())));
    let mut revert = move || {
        if playing.try_peek().is_ok_and(|p| *p)
            && let Ok(mut slot) = playing.try_write()
        {
            *slot = false;
        }
    };
    let Ok(promise) = res else {
        revert();
        return;
    };
    let done = Rc::new(Cell::new(false));
    let (done_ok, done_err) = (Rc::clone(&done), Rc::clone(&done));
    let on_ok = Closure::<dyn FnMut(JsValue)>::new(move |_| done_ok.set(true));
    let mut on_fail = revert;
    let on_err = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        done_err.set(true);
        on_fail();
    });
    let _ = promise.then2(&on_ok, &on_err);
    PENDING.with(|cell| {
        if let Ok(mut list) = cell.try_borrow_mut() {
            list.push((done, on_ok, on_err));
        }
    });
}

#[cfg(target_arch = "wasm32")]
fn sync_audio_playback(
    id: &str,
    playing: bool,
    muted: bool,
    volume: f32,
    playing_sig: Signal<bool>,
) {
    if let Some(audio) = audio_element_by_id(id) {
        audio.set_muted(muted);
        audio.set_volume(f64::from(volume.clamp(0.0, 1.0)));
        if playing && audio.paused() {
            catch_play_rejection(audio.play(), playing_sig);
        } else if !playing && !audio.paused() {
            let _ = audio.pause();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_audio_playback(
    _id: &str,
    _playing: bool,
    _muted: bool,
    _volume: f32,
    _playing_sig: Signal<bool>,
) {
}

#[cfg(target_arch = "wasm32")]
fn seek_audio_element(id: &str, current_time: f64) {
    if current_time.is_finite()
        && let Some(audio) = audio_element_by_id(id)
    {
        audio.set_current_time(current_time.max(0.0));
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn seek_audio_element(_id: &str, _current_time: f64) {}

#[cfg(target_arch = "wasm32")]
fn replay_audio_element(id: &str, playing_sig: Signal<bool>) {
    if let Some(audio) = audio_element_by_id(id) {
        audio.set_current_time(0.0);
        catch_play_rejection(audio.play(), playing_sig);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn replay_audio_element(_id: &str, _playing_sig: Signal<bool>) {}

#[cfg(target_arch = "wasm32")]
fn is_audio_ended(id: &str) -> bool {
    audio_element_by_id(id).is_some_and(|audio| audio.ended())
}

#[cfg(not(target_arch = "wasm32"))]
fn is_audio_ended(_id: &str) -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn read_audio_metrics(id: &str) -> Option<(f64, f64)> {
    let audio = audio_element_by_id(id)?;
    Some((audio.current_time(), audio.duration()))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_audio_metrics(_id: &str) -> Option<(f64, f64)> {
    None
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial track playlist (reactively synced when updated).
    #[props(default)]
    pub tracks: Vec<AudioTrack>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Player control children.
    pub children: Element,
}

/// Top-level audio player region (`role="region"`) hosting a wired `<audio>` element.
#[component]
pub fn Root(props: RootProps) -> Element {
    let tracks_prop = props.tracks;
    let initial_dur = tracks_prop.first().map_or(0.0, |t| t.duration_secs as f64);
    let mut tracks = use_signal(|| tracks_prop.clone());
    let mut current_index = use_signal(|| 0usize);
    let mut playing = use_signal(|| false);
    let muted = use_signal(|| false);
    let volume = use_signal(|| 0.8f32);
    let current_time = use_signal(|| 0.0f64);
    let mut duration = use_signal(|| initial_dur);
    let seek_nonce = use_signal(|| 0u64);
    let mut last_seek_nonce = use_signal(|| 0u64);
    let repeat = use_signal(RepeatMode::default);
    let shuffle = use_signal(|| false);
    let audio_id = use_unique_id();

    use_effect(use_reactive!(|(tracks_prop,)| {
        let len = tracks_prop.len();
        if *tracks.peek() != tracks_prop {
            tracks.set(tracks_prop);
            if len == 0 {
                current_index.set(0);
                duration.set(0.0);
            } else if *current_index.peek() >= len {
                current_index.set(len - 1);
            }
        }
    }));

    let ctx = use_context_provider(|| AudioPlayerContext {
        tracks,
        current_index,
        playing,
        muted,
        volume,
        current_time,
        duration,
        seek_nonce,
        repeat,
        shuffle,
    });

    // Sync playback controls independently of `current_time` ticks to avoid effect churn.
    use_effect(move || {
        let id = audio_id.read().clone();
        let _idx = *current_index.read();
        sync_audio_playback(&id, *playing.read(), *muted.read(), *volume.read(), playing);
    });

    // Sync only explicit programmatic seeks signalled via `seek_nonce`.
    use_effect(move || {
        let nonce = *seek_nonce.read();
        if nonce != *last_seek_nonce.peek() {
            last_seek_nonce.set(nonce);
            let target = *current_time.peek();
            let id = audio_id.peek().clone();
            seek_audio_element(&id, target);
        }
    });

    let active_src = ctx.current_track().and_then(|t| sanitize_resource_url(&t.src));
    let loop_one = *repeat.read() == RepeatMode::One;
    let aid = audio_id.read().clone();

    rsx! {
        section {
            role: "region",
            aria_label: "Audio player",
            "data-slot": "audio-player",
            "data-playing": aria_bool(*playing.read()),
            ..props.attributes,
            audio {
                id: "{aid}",
                src: active_src,
                muted: *muted.read(),
                r#loop: loop_one,
                preload: "metadata",
                "data-slot": "audio-element",
                onplay: move |_| playing.set(true),
                onpause: move |_| {
                    // Ignore the synthetic `pause` event browsers emit right before `ended`.
                    let id = audio_id.peek().clone();
                    if !is_audio_ended(&id) {
                        playing.set(false);
                    }
                },
                onloadedmetadata: move |_| sync_audio_metrics(&audio_id.peek(), None, duration),
                ontimeupdate: move |_| {
                    sync_audio_metrics(&audio_id.peek(), Some(current_time), duration);
                },
                onended: move |_| handle_audio_ended(&audio_id.peek(), ctx),
            }
            {props.children}
        }
    }
}

fn sync_audio_metrics(id: &str, cur_sig: Option<Signal<f64>>, mut dur_sig: Signal<f64>) {
    let Some((cur, dur)) = read_audio_metrics(id) else { return };
    if let Some(mut c) = cur_sig
        && cur.is_finite()
        && (*c.peek() - cur.max(0.0)).abs() > 0.25
    {
        c.set(cur.max(0.0));
    }
    if dur.is_finite() && dur > 0.0 && (*dur_sig.peek() - dur).abs() > 0.25 {
        dur_sig.set(dur);
    }
}

fn handle_audio_ended(id: &str, mut ctx: AudioPlayerContext) {
    let cur = *ctx.current_index.peek();
    let len = ctx.tracks.peek().len();
    let next = ended_next_track(cur, len, *ctx.repeat.peek(), *ctx.shuffle.peek());
    match next {
        Some(next_idx) => {
            ctx.select_track(next_idx);
            ctx.playing.set(true);
            if next_idx == cur || len <= 1 {
                replay_audio_element(id, ctx.playing);
            }
        }
        None => ctx.playing.set(false),
    }
}

/// Shared props for audio player action buttons.
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Play/pause toggle button.
#[component]
pub fn PlayTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let playing = *ctx.playing.read();
    rsx! { button { r#type: "button", aria_label: if playing { "Pause" } else { "Play" }, aria_pressed: aria_bool(playing), "data-slot": "audio-play", onclick: move |_| ctx.toggle_play(), ..props.attributes, {props.children} } }
}

/// Mute/unmute toggle button.
#[component]
pub fn MuteTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let muted = *ctx.muted.read();
    rsx! { button { r#type: "button", aria_label: if muted { "Unmute" } else { "Mute" }, aria_pressed: aria_bool(muted), "data-slot": "audio-mute", onclick: move |_| ctx.toggle_mute(), ..props.attributes, {props.children} } }
}

/// Previous-track button.
#[component]
pub fn PrevTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    rsx! { button { r#type: "button", aria_label: "Previous track", "data-slot": "audio-prev", onclick: move |_| ctx.prev_track(), ..props.attributes, {props.children} } }
}

/// Next-track button.
#[component]
pub fn NextTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    rsx! { button { r#type: "button", aria_label: "Next track", "data-slot": "audio-next", onclick: move |_| ctx.next_track(), ..props.attributes, {props.children} } }
}

/// Shuffle toggle button.
#[component]
pub fn ShuffleTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let shuffle = *ctx.shuffle.read();
    rsx! { button { r#type: "button", aria_label: "Shuffle", aria_pressed: aria_bool(shuffle), "data-slot": "audio-shuffle", onclick: move |_| ctx.toggle_shuffle(), ..props.attributes, {props.children} } }
}

/// Repeat mode cycle button.
#[component]
pub fn RepeatTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_audio_player();
    let mode = ctx.repeat.read().as_str();
    rsx! { button { r#type: "button", aria_label: "Repeat mode: {mode}", "data-slot": "audio-repeat", "data-repeat": mode, onclick: move |_| ctx.cycle_repeat(), ..props.attributes, {props.children} } }
}
