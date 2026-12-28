//! Accessible RSX components for `video_player` primitives with full `<video>` DOM sync.

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{
    VideoPlayerContext, VideoSubtitleTrack, format_media_time, sanitize_media_url, use_video_player,
};
use super::sync;
use crate::core::attributes::use_sync_explicit_id;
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
    let seek_nonce = use_signal(|| 0u64);
    let mut duration = use_signal(|| duration_prop);
    let playback_rate = use_signal(|| 1.0f64);
    let fullscreen = use_signal(|| false);
    let pip = use_signal(|| false);
    let subtitles_enabled = use_signal(|| false);
    let video_id = use_unique_id();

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
        seek_nonce,
        duration,
        playback_rate,
        fullscreen,
        pip,
        subtitles_enabled,
        video_id,
    });
    rsx! {
        section {
            role: "region",
            aria_label: "Video player",
            "data-slot": "video-player",
            "data-playing": aria_bool(*playing.read()),
            "data-muted": aria_bool(*muted.read()),
            "data-fullscreen": aria_bool(*fullscreen.read()),
            "data-pip": aria_bool(*pip.read()),
            "data-subtitles": aria_bool(*subtitles_enabled.read()),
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

fn use_viewport_sync(video_id: Signal<String>, mut ctx: VideoPlayerContext) {
    let mut fs_guard = use_hook(|| CopyValue::new(None::<sync::FullscreenListenerGuard>));
    let mut pip_guard = use_hook(|| CopyValue::new(None::<sync::PipListenerGuard>));
    let mut last_seek_nonce = use_signal(|| 0u64);

    use_effect(move || {
        let id = video_id.read().clone();
        sync::sync_video_playback(
            &id,
            *ctx.playing.read(),
            *ctx.muted.read(),
            *ctx.volume.read(),
            *ctx.playback_rate.read(),
            ctx.playing,
        );
    });
    use_effect(move || {
        let id = video_id.read().clone();
        sync::sync_subtitles(&id, *ctx.subtitles_enabled.read());
    });
    use_effect(move || {
        let nonce = *ctx.seek_nonce.read();
        if nonce != *last_seek_nonce.peek() {
            last_seek_nonce.set(nonce);
            let target = *ctx.current_time.peek();
            let id = video_id.peek().clone();
            sync::seek_video_element(&id, target);
        }
    });
    use_effect(move || {
        let id = video_id.read().clone();
        let guard = sync::add_fullscreen_change_listener(id, move |active| {
            if let Ok(mut fs) = ctx.fullscreen.try_write()
                && *fs != active
            {
                *fs = active;
            }
        });
        fs_guard.set(guard);
    });
    use_effect(move || {
        let id = video_id.read().clone();
        let guard = sync::add_pip_change_listeners(&id, move |active| {
            if let Ok(mut pip) = ctx.pip.try_write()
                && *pip != active
            {
                *pip = active;
            }
        });
        pip_guard.set(guard);
    });
    use_drop(move || {
        if let Ok(mut slot) = fs_guard.try_write() {
            drop(slot.take());
        }
        if let Ok(mut slot) = pip_guard.try_write() {
            drop(slot.take());
        }
    });
}

/// Native `<video>` viewport with sanitized URLs, subtitle tracks, and reactive DOM sync.
#[component]
pub fn Viewport(props: ViewportProps) -> Element {
    let mut ctx = use_video_player();
    let video_id = ctx.video_id;
    use_sync_explicit_id(video_id, &props.attributes);
    let src = props.src.as_deref().and_then(sanitize_media_url);
    let poster = props.poster.as_deref().and_then(sanitize_media_url);
    let mut last_src = use_signal(|| src.clone());
    let src_reset = src.clone();
    use_effect(use_reactive!(|(src_reset,)| {
        if *last_src.peek() != src_reset {
            last_src.set(src_reset);
            if (*ctx.current_time.peek()).abs() > f64::EPSILON {
                ctx.current_time.set(0.0);
            }
            if (*ctx.duration.peek()).abs() > f64::EPSILON {
                ctx.duration.set(0.0);
            }
        }
    }));

    use_viewport_sync(video_id, ctx);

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
            "data-pip": aria_bool(*ctx.pip.read()),
            "data-subtitles": aria_bool(subs_on),
            onplay: move |_| ctx.playing.set(true),
            onpause: move |_| ctx.playing.set(false),
            onended: move |_| ctx.playing.set(false),
            ontimeupdate: move |_| {
                let id = video_id.peek().clone();
                if let Some((cur, dur)) = sync::read_video_metrics(&id) {
                    if cur.is_finite() {
                        let safe = cur.max(0.0);
                        if (*ctx.current_time.peek() - safe).abs() > 0.25 {
                            ctx.current_time.set(safe);
                        }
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
    rsx! {
        button {
            r#type: "button",
            aria_label: "Toggle fullscreen",
            aria_pressed: aria_bool(fs),
            "data-slot": "video-fullscreen",
            onclick: move |_| {
                let next = !*ctx.fullscreen.peek();
                ctx.fullscreen.set(next);
                sync::sync_fullscreen(&ctx.video_id.peek(), next);
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Picture-in-picture toggle button.
#[component]
pub fn PipTrigger(props: TriggerProps) -> Element {
    let mut ctx = use_video_player();
    let pip = *ctx.pip.read();
    rsx! {
        button {
            r#type: "button",
            aria_label: "Toggle picture-in-picture",
            aria_pressed: aria_bool(pip),
            "data-slot": "video-pip",
            onclick: move |_| {
                let next = !*ctx.pip.peek();
                ctx.pip.set(next);
                sync::sync_pip(&ctx.video_id.peek(), next);
            },
            ..props.attributes,
            {props.children}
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
