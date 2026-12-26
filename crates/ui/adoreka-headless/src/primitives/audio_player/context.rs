//! Reactive audio player playlist, playback, repeat, shuffle, and EQ state.

use dioxus::prelude::*;

/// Single audio track descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioTrack {
    /// Track display title.
    pub title: String,
    /// Artist or creator name.
    pub artist: String,
    /// Audio source URL.
    pub src: String,
    /// Known track duration in seconds.
    pub duration_secs: u64,
}

/// Playlist repeat mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepeatMode {
    /// Stop at end of playlist.
    #[default]
    Off,
    /// Loop entire playlist.
    All,
    /// Loop current track.
    One,
}

impl RepeatMode {
    /// Returns the `data-repeat` token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::All => "all",
            Self::One => "one",
        }
    }

    /// Advances `Off -> All -> One -> Off`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

/// Equalizer preset label token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EqPreset {
    /// Flat neutral response.
    #[default]
    Flat,
    /// Enhanced low frequencies.
    Bass,
    /// Clear mid-range speech/vocals.
    Vocal,
    /// Balanced studio reference curve.
    Studio,
}

impl EqPreset {
    /// Returns the human-readable preset name.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::Bass => "Bass Boost",
            Self::Vocal => "Vocal",
            Self::Studio => "Studio",
        }
    }
}

/// Reactive audio controller exposed by [`use_audio_player`].
#[derive(Clone, Copy)]
pub struct AudioPlayerContext {
    /// Track playlist.
    pub tracks: Signal<Vec<AudioTrack>>,
    /// Current track index.
    pub current_index: Signal<usize>,
    /// Playing flag.
    pub playing: Signal<bool>,
    /// Muted flag.
    pub muted: Signal<bool>,
    /// Volume `[0.0, 1.0]`.
    pub volume: Signal<f32>,
    /// Current playback time in seconds.
    pub current_time: Signal<f64>,
    /// Repeat policy.
    pub repeat: Signal<RepeatMode>,
    /// Shuffle toggle flag.
    pub shuffle: Signal<bool>,
}

impl AudioPlayerContext {
    /// Returns the currently selected track, if any.
    pub fn current_track(&self) -> Option<AudioTrack> {
        let idx = *self.current_index.read();
        self.tracks.read().get(idx).cloned()
    }

    /// Toggles play/pause state.
    pub fn toggle_play(&mut self) {
        let next = !*self.playing.read();
        self.playing.set(next);
    }

    /// Toggles muted state.
    pub fn toggle_mute(&mut self) {
        let next = !*self.muted.read();
        self.muted.set(next);
    }

    /// Sets volume clamped to `[0.0, 1.0]`.
    pub fn set_volume(&mut self, vol: f32) {
        let v = if vol.is_finite() { vol.clamp(0.0, 1.0) } else { 0.0 };
        self.volume.set(v);
        if v > 0.0 {
            self.muted.set(false);
        }
    }

    /// Selects track at `index` if in range and resets playback time to `0.0`.
    pub fn select_track(&mut self, index: usize) {
        if index < self.tracks.read().len() {
            self.current_index.set(index);
            self.current_time.set(0.0);
        }
    }

    /// Advances to the next track wrapping modulo playlist length.
    pub fn next_track(&mut self) {
        let len = self.tracks.read().len();
        if len > 0 {
            let next = (*self.current_index.read() + 1) % len;
            self.select_track(next);
        }
    }

    /// Moves to the previous track wrapping modulo playlist length.
    pub fn prev_track(&mut self) {
        let len = self.tracks.read().len();
        if len > 0 {
            let cur = *self.current_index.read();
            self.select_track(if cur == 0 { len - 1 } else { cur - 1 });
        }
    }

    /// Cycles repeat mode (`Off -> All -> One -> Off`).
    pub fn cycle_repeat(&mut self) {
        let next = (*self.repeat.read()).next();
        self.repeat.set(next);
    }

    /// Toggles shuffle mode.
    pub fn toggle_shuffle(&mut self) {
        let next = !*self.shuffle.read();
        self.shuffle.set(next);
    }

    /// Seeks to `secs` clamped to `[0.0, track.duration_secs]`.
    pub fn seek(&mut self, secs: f64) {
        let max = self.current_track().map_or(0.0, |t| t.duration_secs as f64);
        let safe = if secs.is_finite() { secs.clamp(0.0, max.max(0.0)) } else { 0.0 };
        self.current_time.set(safe);
    }

    /// Formats the current playback position as `MM:SS`.
    pub fn formatted_time(&self) -> String {
        let total = (*self.current_time.read()).max(0.0) as u64;
        format!("{:02}:{:02}", total / 60, total % 60)
    }
}

/// Returns the enclosing [`AudioPlayerContext`].
pub fn use_audio_player() -> AudioPlayerContext {
    use_context::<AudioPlayerContext>()
}
