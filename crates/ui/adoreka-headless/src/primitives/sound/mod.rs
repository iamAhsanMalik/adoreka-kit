//! Headless UI sound-feedback state provider with Web Audio synthesis on `wasm32`.

mod synth;

use dioxus::prelude::*;

use crate::core::aria_bool;

pub use synth::{SoundEvent, SoundProfile, SoundTuner, SoundWaveform};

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
    /// Toggles enabled/muted state without subscribing the caller.
    pub fn toggle(&mut self) {
        let next = !*self.enabled.peek();
        self.enabled.set(next);
    }

    /// Records and triggers a sound event using the active profile.
    pub fn play(&mut self, event: SoundEvent) {
        let tuner = self.profile.peek().tuner();
        self.play_custom(event, tuner);
    }

    /// Records and triggers a sound event with custom sanitized tuning parameters.
    pub fn play_custom(&mut self, event: SoundEvent, tuner: SoundTuner) {
        let safe = tuner.sanitized();
        if *self.enabled.peek() && safe.gain > 0.0 {
            self.last_event.set(Some(event));
            synth::synthesize_web_audio(event, safe);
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

/// Provides [`SoundContext`] to descendants without subscribing the provider body to signal reads.
#[component]
pub fn Provider(props: ProviderProps) -> Element {
    let enabled = use_signal(|| props.default_enabled);
    let profile = use_signal(|| props.default_profile);
    let last_event = use_signal(|| None::<SoundEvent>);
    use_context_provider(|| SoundContext { enabled, profile, last_event });
    rsx! {
        div {
            "data-slot": "sound-provider",
            SoundStatusMeta {}
            {props.children}
        }
    }
}

/// Tiny reactive leaf carrying sound state metadata so toggling sound never re-renders app children.
#[component]
fn SoundStatusMeta() -> Element {
    let ctx = use_context::<SoundContext>();
    rsx! {
        span {
            hidden: true,
            aria_hidden: "true",
            "data-sound-enabled": aria_bool(*ctx.enabled.read()),
            "data-sound-profile": ctx.profile.read().as_str(),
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
