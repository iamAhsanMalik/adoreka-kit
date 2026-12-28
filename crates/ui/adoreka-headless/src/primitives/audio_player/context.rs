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

const fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Computes a deterministic non-repeating shuffle step coprime to `len`.
///
/// Guarantees a full-period permutation over `0..len` without extra crate dependencies.
const fn shuffle_step(len: usize) -> usize {
    if len <= 2 {
        return 1;
    }
    let raw = len.saturating_mul(618) / 1000;
    let start = if raw < 2 { 2 } else { raw };
    let mut offset = 0usize;
    while offset < len {
        let candidate = (start + offset) % len;
        if candidate >= 2 && (len <= 4 || candidate < len - 1) && gcd(candidate, len) == 1 {
            return candidate;
        }
        offset += 1;
    }
    1
}

/// Computes the next track index for a playlist of `len` tracks.
///
/// When `shuffle` is enabled and `len > 1`, advances by a deterministic coprime stride so every
/// track is visited once before repeating and never repeats the immediately playing track.
#[must_use]
pub const fn next_track_index(current: usize, len: usize, shuffle: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if len == 1 {
        return Some(0);
    }
    let cur = current % len;
    if shuffle { Some((cur + shuffle_step(len)) % len) } else { Some((cur + 1) % len) }
}

/// Computes the previous track index for a playlist of `len` tracks.
///
/// Exact inverse of [`next_track_index`] for both sequential and shuffle modes.
#[must_use]
pub const fn prev_track_index(current: usize, len: usize, shuffle: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if len == 1 {
        return Some(0);
    }
    let cur = current % len;
    let step = if shuffle { shuffle_step(len) } else { 1 };
    Some((cur + len - (step % len)) % len)
}

/// Determines whether playback should advance or stop when the current track finishes.
///
/// Returns `Some(next_index)` to continue playing that track, or `None` to stop playback.
#[must_use]
pub const fn ended_next_track(
    current: usize,
    len: usize,
    repeat: RepeatMode,
    shuffle: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match repeat {
        RepeatMode::One => {
            if current < len {
                Some(current)
            } else {
                Some(len - 1)
            }
        }
        RepeatMode::All => next_track_index(current, len, shuffle),
        RepeatMode::Off => {
            if current + 1 < len {
                Some(current + 1)
            } else {
                None
            }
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
    /// Live track duration in seconds (synced from `<audio>` metadata when available).
    pub duration: Signal<f64>,
    /// Monotonic counter incremented on every explicit [`Self::seek`] request.
    pub seek_nonce: Signal<u64>,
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
        let next_dur = self.tracks.read().get(index).map(|t| t.duration_secs as f64);
        if let Some(dur) = next_dur {
            self.current_index.set(index);
            self.current_time.set(0.0);
            self.duration.set(dur);
        }
    }

    /// Advances to the next track respecting shuffle mode and wrapping modulo playlist length.
    pub fn next_track(&mut self) {
        let len = self.tracks.read().len();
        let cur = *self.current_index.read();
        let shuffle = *self.shuffle.read();
        if let Some(next) = next_track_index(cur, len, shuffle) {
            self.select_track(next);
        }
    }

    /// Moves to the previous track respecting shuffle mode and wrapping modulo playlist length.
    pub fn prev_track(&mut self) {
        let len = self.tracks.read().len();
        let cur = *self.current_index.read();
        let shuffle = *self.shuffle.read();
        if let Some(prev) = prev_track_index(cur, len, shuffle) {
            self.select_track(prev);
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

    /// Returns the effective track duration in seconds, preferring live DOM metadata.
    pub fn effective_duration(&self) -> f64 {
        let live = *self.duration.read();
        if live.is_finite() && live > 0.0 {
            live
        } else {
            self.current_track().map_or(0.0, |t| t.duration_secs as f64)
        }
    }

    /// Seeks to `secs` clamped to `[0.0, effective_duration]`, incrementing [`Self::seek_nonce`].
    pub fn seek(&mut self, secs: f64) {
        let max = self.effective_duration();
        let safe = if secs.is_finite() { secs.clamp(0.0, max.max(0.0)) } else { 0.0 };
        self.current_time.set(safe);
        let next_nonce = (*self.seek_nonce.peek()).wrapping_add(1);
        self.seek_nonce.set(next_nonce);
    }

    /// Formats the current playback position as `MM:SS`.
    pub fn formatted_time(&self) -> String {
        let raw = *self.current_time.read();
        let total = if raw.is_finite() { raw.max(0.0) as u64 } else { 0 };
        format!("{:02}:{:02}", total / 60, total % 60)
    }
}

/// Returns the enclosing [`AudioPlayerContext`].
pub fn use_audio_player() -> AudioPlayerContext {
    use_context::<AudioPlayerContext>()
}
