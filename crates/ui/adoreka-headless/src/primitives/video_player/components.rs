//! Accessible RSX components for `video_player` primitives with full `<video>` DOM sync.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{
    VideoPlayerContext, VideoSubtitleTrack, format_media_time, sanitize_media_url, use_video_player,
};
use super::sync;
use crate::core::{aria_bool, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional known duration in seconds (reactively synced when updated).
    #[props(default = 0.0)]
    pub duration: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Viewport and control children.
    pub children: Element,
}

/// Top-level video player region (`role="region"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let duration_prop = if props.duration.is_finite() { props.duration.max(0.0) } else { 0.0 };
    let playing = use_signal(|| false);
    let muted = use_signal(|| false);
    let volume = use_signal(|| 1.0f32);
    let current_time = use_signal(|| 0.0f64);
    let mut duration = use_signal(|| duration_prop);
    let playback_rate = use_signal(|| 1.0f64);
    let fullscreen = use_signal(|| false);
    let pip = use_signal(|| false);
    let subtitles_enabled = use_signal(|| false);

    use_effect(use_reactive!(|(duration_prop,)| {
        if (*duration.peek() - duration_prop).abs() > f64::EPSILON {
            duration.set(duration_prop);
        }
    }));

    use_context_provider(|| VideoPlayerContext {
        playing,
        muted,
        volume,
        current_time,
        duration,
        playback_rate,
        fullscreen,
        pip,
        subtitles_enabled,
    });
    rsx! {
        section {
            role: "region",
            aria_label: "Video player",
            "data-slot": "video-player",
            "data-playing": aria_bool(*playing.read()),
            "data-muted": aria_bool(*muted.read()),
            "data-fullscreen": aria_bool(*fullscreen.read()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Viewport`].
#[derive(Props, Clone, PartialEq)]
pub struct ViewportProps {
    /// Media URL sanitized via [`sanitize_media_url`].
    #[props(default)]
    pub src: Option<String>,
    /// Optional poster image URL sanitized via [`sanitize_media_url`].
    #[props(default)]
    pub poster: Option<String>,
    /// Optional subtitle/caption tracks rendered as `<track>` elements.
    #[props(default)]
    pub subtitles: Vec<VideoSubtitleTrack>,
    /// Loops playback when `true`.
    #[props(default = false)]
    pub r#loop: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Native `<video>` viewport with sanitized URLs, subtitle tracks, and reactive DOM sync.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_video_player();
    let video_id = use_unique_id();
    let src = props.src.as_deref().and_then(sanitize_media_url);
    let poster = props.poster.as_deref().and_then(sanitize_media_url);

    use_effect(move || {
        let id = video_id.read().clone();
        sync::sync_video_element(
            &id,
            *ctx.playing.read(),
            *ctx.muted.read(),
            *ctx.volume.read(),
            *ctx.playback_rate.read(),
            *ctx.fullscreen.read(),
            *ctx.current_time.read(),
        );
    });

    let vid = video_id.read().clone();
    let subs_on = *ctx.subtitles_enabled.read();
    rsx! {
        video {
            id: "{vid}",
            src: src,
            poster: poster,
            muted: *ctx.muted.read(),
            r#loop: props.r#loop,
            playsinline: true,
            preload: "metadata",
            "data-slot": "video-viewport",
            "data-playing": aria_bool(*ctx.playing.read()),
            "data-rate": "{*ctx.playback_rate.read()}",
            onplay: move |_| ctx.playing.set(true),
            onpause: move |_| ctx.playing.set(false),
            onended: move |_| ctx.playing.set(false),
            ontimeupdate: move |_| {
                let id = video_id.peek().clone();
                if let Some((cur, dur)) = sync::read_video_metrics(&id) {
                    if cur.is_finite() && (*ctx.current_time.peek() - cur).abs() > 0.25 {
                        ctx.current_time.set(cur.max(0.0));
                    }
                    if dur.is_finite() && dur > 0.0 && (*ctx.duration.peek() - dur).abs() > 0.25 {
                        ctx.duration.set(dur);
                    }
                }
            },
            onloadedmetadata: move |_| {
                let id = video_id.peek().clone();
                if let Some((_, dur)) = sync::read_video_metrics(&id)
                    && dur.is_finite()
                    && dur > 0.0
                    && (*ctx.duration.peek() - dur).abs() > 0.25
                {
                    ctx.duration.set(dur);
                }
            },
            ..props.attributes,
            for (idx, track) in props.subtitles.iter().enumerate() {
                if let Some(safe_track) = sanitize_media_url(&track.src) {
                    track {
                        key: "{idx}",
                        kind: "subtitles",
                        label: "{track.label}",
                        srclang: "{track.srclang}",
                        src: "{safe_track}",
                        default: subs_on && idx == 0,
                    }
                }
            }
        }
    }
}

/// Shared props for video player control buttons.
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
    let mut ctx = use_video_player();
    let playing = *ctx.playing.read();
    rsx! { button { r#type: "button", aria_label: if playing { "Pause" } else { "Play" }, aria_pressed: aria_bool(playing), "data-slot": "video-play", onclick: move |_| ctx.toggle_play(), ..props.attributes, {props.children} } }
}

/// Mute/unmute toggle button.
#[component]
pub fn MuteTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let muted = *ctx.muted.read();
    rsx! { button { r#type: "button", aria_label: if muted { "Unmute" } else { "Mute" }, aria_pressed: aria_bool(muted), "data-slot": "video-mute", onclick: move |_| ctx.toggle_mute(), ..props.attributes, {props.children} } }
}

/// Playback speed cycle button.
#[component]
pub fn PlaybackRateTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let rate = *ctx.playback_rate.read();
    rsx! { button { r#type: "button", aria_label: "Playback speed {rate}x", "data-slot": "video-rate", onclick: move |_| ctx.cycle_playback_rate(), ..props.attributes, "{rate}x" } }
}

/// Fullscreen toggle button.
#[component]
pub fn FullscreenTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let fs = *ctx.fullscreen.read();
    rsx! { button { r#type: "button", aria_label: "Toggle fullscreen", aria_pressed: aria_bool(fs), "data-slot": "video-fullscreen", onclick: move |_| ctx.toggle_fullscreen(), ..props.attributes, {props.children} } }
}

/// Picture-in-picture toggle button.
#[component]
pub fn PipTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let pip = *ctx.pip.read();
    rsx! { button { r#type: "button", aria_label: "Toggle picture-in-picture", aria_pressed: aria_bool(pip), "data-slot": "video-pip", onclick: move |_| ctx.toggle_pip(), ..props.attributes, {props.children} } }
}

/// Props for [`SeekBar`].
#[derive(Props, Clone, PartialEq)]
pub struct SeekBarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Keyboard-accessible seek slider (`role="slider"`).
#[component]
pub fn SeekBar(props: SeekBarProps) -> Element {
    let mut ctx = use_video_player();
    let max = (*ctx.duration.read()).round() as u64;
    let cur = (*ctx.current_time.read()).round() as u64;
    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: "Seek video",
            aria_valuemin: "0",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            "data-slot": "video-seek",
            onkeydown: move |evt: KeyboardEvent| {
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => {
                        evt.prevent_default();
                        ctx.seek_by(5.0);
                    }
                    Key::Named(NamedKey::ArrowLeft) => {
                        evt.prevent_default();
                        ctx.seek_by(-5.0);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.seek(0.0);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        let dur = *ctx.duration.read();
                        ctx.seek(dur);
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

/// Keyboard-accessible volume slider (`role="slider"`).
#[component]
pub fn VolumeSlider(props: VolumeSliderProps) -> Element {
    let mut ctx = use_video_player();
    let pct = ((*ctx.volume.read()) * 100.0).round() as i32;
    rsx! {
        button {
            r#type: "button",
            role: "slider",
            aria_label: "Volume",
            aria_valuemin: "0",
            aria_valuemax: "100",
            aria_valuenow: "{pct}",
            "data-slot": "video-volume",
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

/// Props for [`TimeDisplay`].
#[derive(Props, Clone, PartialEq)]
pub struct TimeDisplayProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Displays formatted `current / duration` playback time.
#[component]
pub fn TimeDisplay(props: TimeDisplayProps) -> Element {
    let ctx = use_video_player();
    let cur = format_media_time(*ctx.current_time.read());
    let dur = format_media_time(*ctx.duration.read());
    rsx! { span { "data-slot": "video-time", ..props.attributes, "{cur} / {dur}" } }
}
