//! Accessible RSX controls for `audio_player` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{AudioPlayerContext, AudioTrack, RepeatMode, use_audio_player};
use crate::core::aria_bool;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial track playlist.
    #[props(default)]
    pub tracks: Vec<AudioTrack>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Player control children.
    pub children: Element,
}

/// Top-level audio player region (`role="region"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let tracks = use_signal(|| props.tracks);
    let current_index = use_signal(|| 0usize);
    let playing = use_signal(|| false);
    let muted = use_signal(|| false);
    let volume = use_signal(|| 0.8f32);
    let current_time = use_signal(|| 0.0f64);
    let repeat = use_signal(RepeatMode::default);
    let shuffle = use_signal(|| false);
    use_context_provider(|| AudioPlayerContext {
        tracks,
        current_index,
        playing,
        muted,
        volume,
        current_time,
        repeat,
        shuffle,
    });
    rsx! {
        section {
            role: "region",
            aria_label: "Audio player",
            "data-slot": "audio-player",
            "data-playing": aria_bool(*playing.read()),
            ..props.attributes,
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
                let delta = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => 5.0,
                    Key::Named(NamedKey::ArrowLeft) => -5.0,
                    _ => return,
                };
                evt.prevent_default();
                let next = *ctx.current_time.read() + delta;
                ctx.seek(next);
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
                let delta = match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => 0.05f32,
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => -0.05f32,
                    _ => return,
                };
                evt.prevent_default();
                let next = *ctx.volume.read() + delta;
                ctx.set_volume(next);
            },
            ..props.attributes,
        }
    }
}
