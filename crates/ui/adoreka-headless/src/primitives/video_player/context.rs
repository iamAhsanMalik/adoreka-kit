//! Reactive state and URL/time helpers for `video_player` primitives.

use dioxus::prelude::*;

/// Formats playback seconds as `MM:SS` or `H:MM:SS`.
pub fn format_media_time(seconds: f64) -> String {
    let total = if seconds.is_finite() { seconds.max(0.0) as u64 } else { 0 };
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m:02}:{s:02}") }
}

/// Validates a media URL, permitting `http(s)`, `blob:`, and relative paths only.
pub fn sanitize_media_url(url: &str) -> Option<String> {
    crate::core::sanitize::sanitize_resource_url(url)
}

/// Chapter marker along the video timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct VideoChapter {
    /// Chapter display title.
    pub title: String,
    /// Start timestamp in seconds.
    pub start_secs: f64,
}

/// Subtitle/caption track metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoSubtitleTrack {
    /// Display label (e.g. `"English"`).
    pub label: String,
    /// BCP-47 language tag (e.g. `"en"`).
    pub srclang: String,
    /// Track source URL.
    pub src: String,
}

/// Selectable video quality tier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoQuality {
    /// Tier label (e.g. `"1080p"`).
    pub label: String,
    /// Media URL for this quality tier.
    pub src: String,
}

/// Reactive video controller exposed by [`use_video_player`].
#[derive(Clone, Copy)]
pub struct VideoPlayerContext {
    /// Playing flag.
    pub playing: Signal<bool>,
    /// Muted flag.
    pub muted: Signal<bool>,
    /// Volume `[0.0, 1.0]`.
    pub volume: Signal<f32>,
    /// Current playback time in seconds.
    pub current_time: Signal<f64>,
    /// Monotonic counter incremented on every explicit [`Self::seek`] request.
    pub seek_nonce: Signal<u64>,
    /// Known duration in seconds.
    pub duration: Signal<f64>,
    /// Playback speed multiplier (`0.5..=2.0`).
    pub playback_rate: Signal<f64>,
    /// Fullscreen intent flag.
    pub fullscreen: Signal<bool>,
    /// Picture-in-picture intent flag.
    pub pip: Signal<bool>,
    /// Subtitles visibility flag.
    pub subtitles_enabled: Signal<bool>,
    pub(super) video_id: Signal<String>,
}

impl VideoPlayerContext {
    /// Toggles play/pause state.
    pub fn toggle_play(&mut self) {
        let next = !*self.playing.read();
        self.playing.set(next);
    }

    /// Toggles mute state.
    pub fn toggle_mute(&mut self) {
        let next = !*self.muted.read();
        self.muted.set(next);
    }

    /// Seeks to `secs` clamped to `[0.0, duration]`, incrementing [`Self::seek_nonce`].
    pub fn seek(&mut self, secs: f64) {
        let max = (*self.duration.read()).max(0.0);
        let safe = if secs.is_finite() { secs.clamp(0.0, max) } else { 0.0 };
        self.current_time.set(safe);
        let next_nonce = (*self.seek_nonce.peek()).wrapping_add(1);
        self.seek_nonce.set(next_nonce);
    }

    /// Seeks relative to current playback time.
    pub fn seek_by(&mut self, delta: f64) {
        let next = *self.current_time.read() + delta;
        self.seek(next);
    }

    /// Sets volume clamped to `[0.0, 1.0]`.
    pub fn set_volume(&mut self, vol: f32) {
        let v = if vol.is_finite() { vol.clamp(0.0, 1.0) } else { 0.0 };
        self.volume.set(v);
        if v > 0.0 {
            self.muted.set(false);
        }
    }

    /// Cycles playback speed (`1.0 -> 1.25 -> 1.5 -> 2.0 -> 0.5 -> 1.0`).
    pub fn cycle_playback_rate(&mut self) {
        let cur = *self.playback_rate.read();
        let next = if cur < 1.0 {
            1.0
        } else if cur < 1.25 {
            1.25
        } else if cur < 1.5 {
            1.5
        } else if cur < 2.0 {
            2.0
        } else {
            0.5
        };
        self.playback_rate.set(next);
    }

    /// Toggles fullscreen state flag.
    pub fn toggle_fullscreen(&mut self) {
        let next = !*self.fullscreen.read();
        self.fullscreen.set(next);
    }

    /// Toggles picture-in-picture state flag.
    pub fn toggle_pip(&mut self) {
        let next = !*self.pip.read();
        self.pip.set(next);
    }

    /// Toggles captions/subtitles visibility.
    pub fn toggle_subtitles(&mut self) {
        let next = !*self.subtitles_enabled.read();
        self.subtitles_enabled.set(next);
    }
}

/// Returns the enclosing [`VideoPlayerContext`].
pub fn use_video_player() -> VideoPlayerContext {
    use_context::<VideoPlayerContext>()
}
