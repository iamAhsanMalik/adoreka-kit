//! Headless UI sound-feedback state provider and toggle primitive (zero `document::eval`).

use dioxus::prelude::*;

use crate::core::aria_bool;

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

/// Reactive sound feedback controller exposed by [`use_sound`].
#[derive(Clone, Copy)]
pub struct SoundContext {
    /// Whether sound cues are currently enabled.
    pub enabled: Signal<bool>,
    /// Active profile preset.
    pub profile: Signal<SoundProfile>,
    /// Most recently triggered event, if any.
    pub last_event: Signal<Option<SoundEvent>>,
}

impl SoundContext {
    /// Toggles enabled/muted state.
    pub fn toggle(&mut self) {
        let next = !*self.enabled.read();
        self.enabled.set(next);
    }

    /// Records and triggers a sound event using the active profile.
    pub fn play(&mut self, event: SoundEvent) {
        let tuner = self.profile.read().tuner();
        self.play_custom(event, tuner);
    }

    /// Records and triggers a sound event with custom sanitized tuning parameters.
    pub fn play_custom(&mut self, event: SoundEvent, tuner: SoundTuner) {
        if *self.enabled.read() && tuner.sanitized().gain > 0.0 {
            self.last_event.set(Some(event));
        }
    }
}

/// Returns the enclosing [`SoundContext`].
pub fn use_sound() -> SoundContext {
    use_context::<SoundContext>()
}

/// Returns the enclosing [`SoundContext`] if mounted inside a [`Provider`].
pub fn try_use_sound() -> Option<SoundContext> {
    try_use_context::<SoundContext>()
}

/// Convenience helper playing `event` when a [`Provider`] is present.
pub fn play_sound(event: SoundEvent) {
    if let Some(mut ctx) = try_use_sound() {
        ctx.play(event);
    }
}

/// Props for [`Provider`].
#[derive(Props, Clone, PartialEq)]
pub struct ProviderProps {
    /// Initial enabled flag.
    #[props(default = false)]
    pub default_enabled: bool,
    /// Initial sound profile preset.
    #[props(default)]
    pub default_profile: SoundProfile,
    /// Descendant subtree.
    pub children: Element,
}

/// Provides [`SoundContext`] to descendants.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let enabled = use_signal(|| props.default_enabled);
    let profile = use_signal(|| props.default_profile);
    let last_event = use_signal(|| None::<SoundEvent>);
    use_context_provider(|| SoundContext { enabled, profile, last_event });
    rsx! {
        div {
            "data-slot": "sound-provider",
            "data-sound-enabled": aria_bool(*enabled.read()),
            "data-sound-profile": profile.read().as_str(),
            {props.children}
        }
    }
}

/// Props for [`Region`].
#[derive(Props, Clone, PartialEq)]
pub struct RegionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Scoped interactive subtree.
    pub children: Element,
}

/// Container marking a region with sound cue metadata.
#[component]
pub fn Region(props: RegionProps) -> Element {
    rsx! { div { "data-slot": "sound-region", ..props.attributes, {props.children} } }
}

/// Props for [`Toggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ToggleProps {
    /// Accessible toggle label.
    #[props(default = "Toggle sound effects".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Accessible mute/unmute toggle button (`aria-pressed`).
#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    let mut ctx = use_context::<SoundContext>();
    let enabled = *ctx.enabled.read();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_pressed: aria_bool(enabled),
            "data-slot": "sound-toggle",
            onclick: move |_| ctx.toggle(),
            ..props.attributes,
            {props.children}
        }
    }
}
