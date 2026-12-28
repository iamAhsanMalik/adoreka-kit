//! Sound cue tokens, profiles, tuning sanitization, and `wasm32` Web Audio synthesis.

/// Semantic UI interaction sound event token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEvent {
    /// Subtle tap/click feedback.
    Click,
    /// Positive completion chime.
    Success,
    /// Error or validation alert tone.
    Error,
    /// Incoming notification cue.
    Notify,
}

impl SoundEvent {
    /// Returns the string token name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Click => "click",
            Self::Success => "success",
            Self::Error => "error",
            Self::Notify => "notify",
        }
    }

    /// Returns the pitch multiplier for this semantic cue.
    pub const fn pitch_multiplier(self) -> f32 {
        match self {
            Self::Click => 1.0,
            Self::Success => 1.25,
            Self::Error => 0.72,
            Self::Notify => 1.12,
        }
    }
}

/// Oscillator waveform shape for synthesized feedback cues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SoundWaveform {
    /// Pure smooth sine wave.
    #[default]
    Sine,
    /// Soft triangle wave.
    Triangle,
    /// Crisp square wave.
    Square,
}

impl SoundWaveform {
    /// Returns the Web Audio oscillator type token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sine => "sine",
            Self::Triangle => "triangle",
            Self::Square => "square",
        }
    }
}

/// Tuning parameters for synthesized feedback cues.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoundTuner {
    /// Gain level in `[0.0, 1.0]`.
    pub gain: f32,
    /// Base frequency in Hertz `[80.0, 4000.0]`.
    pub frequency_hz: f32,
    /// Tone duration in milliseconds `[10, 1500]`.
    pub duration_ms: u32,
    /// Oscillator waveform shape.
    pub waveform: SoundWaveform,
}

impl Default for SoundTuner {
    fn default() -> Self {
        Self { gain: 0.12, frequency_hz: 520.0, duration_ms: 80, waveform: SoundWaveform::Sine }
    }
}

impl SoundTuner {
    /// Clamps gain, frequency, and duration to safe audible bounds.
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            gain: if self.gain.is_finite() { self.gain.clamp(0.0, 1.0) } else { 0.0 },
            frequency_hz: if self.frequency_hz.is_finite() {
                self.frequency_hz.clamp(80.0, 4000.0)
            } else {
                440.0
            },
            duration_ms: self.duration_ms.clamp(10, 1500),
            waveform: self.waveform,
        }
    }
}

/// Built-in sound profile presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SoundProfile {
    /// Soft, unobtrusive feedback.
    #[default]
    Subtle,
    /// Bright, slightly sharper feedback.
    Crisp,
    /// Completely silenced.
    Muted,
}

impl SoundProfile {
    /// Returns the string token name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subtle => "subtle",
            Self::Crisp => "crisp",
            Self::Muted => "muted",
        }
    }

    /// Returns the default [`SoundTuner`] for this profile.
    pub const fn tuner(self) -> SoundTuner {
        match self {
            Self::Subtle => SoundTuner {
                gain: 0.1,
                frequency_hz: 480.0,
                duration_ms: 65,
                waveform: SoundWaveform::Sine,
            },
            Self::Crisp => SoundTuner {
                gain: 0.16,
                frequency_hz: 720.0,
                duration_ms: 45,
                waveform: SoundWaveform::Triangle,
            },
            Self::Muted => SoundTuner {
                gain: 0.0,
                frequency_hz: 440.0,
                duration_ms: 10,
                waveform: SoundWaveform::Sine,
            },
        }
    }

    /// Parses a profile token case-insensitively.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "subtle" => Some(Self::Subtle),
            "crisp" => Some(Self::Crisp),
            "muted" => Some(Self::Muted),
            _ => None,
        }
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static SHARED_AUDIO_CTX: std::cell::RefCell<Option<web_sys::AudioContext>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
fn with_audio_context(f: impl FnOnce(&web_sys::AudioContext)) {
    SHARED_AUDIO_CTX.with(|cell| {
        let Ok(mut slot) = cell.try_borrow_mut() else { return };
        let needs_create =
            slot.as_ref().is_none_or(|c| c.state() == web_sys::AudioContextState::Closed);
        if needs_create {
            *slot = web_sys::AudioContext::new().ok();
        }
        if let Some(ctx) = slot.as_ref() {
            if ctx.state() == web_sys::AudioContextState::Suspended {
                let _ = ctx.resume();
            }
            f(ctx);
        }
    });
}

#[cfg(target_arch = "wasm32")]
pub(super) fn synthesize_web_audio(event: SoundEvent, tuner: SoundTuner) {
    with_audio_context(|ctx| {
        let (Ok(osc), Ok(gain)) = (ctx.create_oscillator(), ctx.create_gain()) else {
            return;
        };
        osc.set_type(match tuner.waveform {
            SoundWaveform::Sine => web_sys::OscillatorType::Sine,
            SoundWaveform::Triangle => web_sys::OscillatorType::Triangle,
            SoundWaveform::Square => web_sys::OscillatorType::Square,
        });
        let freq = (tuner.frequency_hz * event.pitch_multiplier()).clamp(80.0, 4000.0);
        let now = ctx.current_time();
        let end = now + f64::from(tuner.duration_ms) / 1000.0;
        let _ = osc.frequency().set_value_at_time(freq, now);
        let _ = gain.gain().set_value_at_time(tuner.gain, now);
        let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, end);
        if osc.connect_with_audio_node(&gain).is_ok()
            && gain.connect_with_audio_node(&ctx.destination()).is_ok()
        {
            let _ = osc.start_with_when(now);
            let _ = osc.stop_with_when(end);
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn synthesize_web_audio(_event: SoundEvent, _tuner: SoundTuner) {}
