//! Accessible RSX controls for `audio_player` primitives with native `<audio>` playback sync.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{AudioPlayerContext, AudioTrack, RepeatMode, use_audio_player};
use crate::core::sanitize::sanitize_resource_url;
use crate::core::{aria_bool, use_unique_id};

#[cfg(target_arch = "wasm32")]
fn sync_audio_element(id: &str, playing: bool, muted: bool, volume: f32, current_time: f64) {
    use wasm_bindgen::JsCast;
    if let Some(doc) = web_sys::window().and_then(|w| w.document())
        && let Some(el) = doc.get_element_by_id(id)
        && let Ok(audio) = el.dyn_into::<web_sys::HtmlAudioElement>()
    {
        audio.set_muted(muted);
        audio.set_volume(f64::from(volume.clamp(0.0, 1.0)));
        if current_time.is_finite() && (audio.current_time() - current_time).abs() > 0.5 {
            audio.set_current_time(current_time.max(0.0));
        }
        if playing && audio.paused() {
            let _ = audio.play();
        } else if !playing && !audio.paused() {
            let _ = audio.pause();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_audio_element(_id: &str, _playing: bool, _muted: bool, _volume: f32, _current_time: f64) {}

#[cfg(target_arch = "wasm32")]
fn read_audio_current_time(id: &str) -> Option<f64> {
    use wasm_bindgen::JsCast;
    let audio = web_sys::window()?
        .document()?
        .get_element_by_id(id)?
        .dyn_into::<web_sys::HtmlAudioElement>()
        .ok()?;
    Some(audio.current_time())
}

#[cfg(not(target_arch = "wasm32"))]
fn read_audio_current_time(_id: &str) -> Option<f64> {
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
    let mut tracks = use_signal(|| tracks_prop.clone());
    let mut current_index = use_signal(|| 0usize);
    let mut playing = use_signal(|| false);
    let muted = use_signal(|| false);
    let volume = use_signal(|| 0.8f32);
    let mut current_time = use_signal(|| 0.0f64);
    let repeat = use_signal(RepeatMode::default);
    let shuffle = use_signal(|| false);
    let audio_id = use_unique_id();

    use_effect(use_reactive!(|(tracks_prop,)| {
        let len = tracks_prop.len();
        if *tracks.peek() != tracks_prop {
            tracks.set(tracks_prop);
            if len == 0 {
                current_index.set(0);
            } else if *current_index.peek() >= len {
                current_index.set(len - 1);
            }
        }
    }));

    let mut ctx = use_context_provider(|| AudioPlayerContext {
        tracks,
        current_index,
        playing,
        muted,
        volume,
        current_time,
        repeat,
        shuffle,
    });

    use_effect(move || {
        let id = audio_id.read().clone();
        sync_audio_element(
            &id,
            *playing.read(),
            *muted.read(),
            *volume.read(),
            *current_time.read(),
        );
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
                onpause: move |_| playing.set(false),
                ontimeupdate: move |_| {
                    let id = audio_id.peek().clone();
                    if let Some(cur) = read_audio_current_time(&id)
                        && cur.is_finite()
                        && (*current_time.peek() - cur).abs() > 0.25
                    {
                        current_time.set(cur.max(0.0));
                    }
                },
                onended: move |_| {
                    match *repeat.read() {
                        RepeatMode::One => current_time.set(0.0),
                        RepeatMode::All => ctx.next_track(),
                        RepeatMode::Off => playing.set(false),
                    }
                },
            }
            {props.children}
        }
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

/// Props for [`SeekBar`].
#[derive(Props, Clone, PartialEq)]
pub struct SeekBarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Keyboard-accessible playback seek slider (`role="slider"`).
#[component]
pub fn SeekBar(props: SeekBarProps) -> Element {
    let mut ctx = use_audio_player();
    let max = ctx.current_track().map_or(0, |t| t.duration_secs);
    let cur = (*ctx.current_time.read()).round() as u64;
    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: "Seek",
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            "data-slot": "audio-seek",
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        evt.prevent_default();
                        let next = *ctx.current_time.read() + 5.0;
                        ctx.seek(next);
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        evt.prevent_default();
                        let next = *ctx.current_time.read() - 5.0;
                        ctx.seek(next);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.seek(0.0);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.seek(max as f64);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`VolumeSlider`].
#[derive(Props, Clone, PartialEq)]
pub struct VolumeSliderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Keyboard-accessible volume slider (`role="slider"`, `0..=100`).
#[component]
pub fn VolumeSlider(props: VolumeSliderProps) -> Element {
    let mut ctx = use_audio_player();
    let pct = ((*ctx.volume.read()) * 100.0).round() as i32;
    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: "Volume",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct}",
            "data-slot": "audio-volume",
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        let next = *ctx.volume.read() + 0.05f32;
                        ctx.set_volume(next);
                    }
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        let next = *ctx.volume.read() - 0.05f32;
                        ctx.set_volume(next);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.set_volume(0.0);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.set_volume(1.0);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}
