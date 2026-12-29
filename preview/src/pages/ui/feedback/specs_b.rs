//! Static API specs for Feedback & Status (part 2: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SOUND_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Sound Feedback",
    description: "Zero-eval UI sound cue context supporting Subtle, Crisp, and Muted presets, sanitized SoundTuner bounds, and accessible mute toggle.",
    badge: Some("Audio"),
    styled_code: r#"use adoreka_kit::ui::sound::{self, SoundEvent, SoundProfile};
use dioxus::prelude::*;

#[component]
pub fn SoundFeedbackDemo() -> Element {
    rsx! {
        sound::Provider { default_profile: SoundProfile::Subtle,
            sound::Toggle { "Sound" }
            sound::Region { "Audio cues active" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::sound::{self, SoundProfile};
use dioxus::prelude::*;

#[component]
pub fn HeadlessSound() -> Element {
    rsx! { sound::Provider { default_profile: SoundProfile::Subtle, sound::Toggle { "Sound" } } }
}"#,
    anatomy: "sound::Provider { Region { Toggle {} } }  // use_sound().play(SoundEvent::Click)",
    parts: &[
        PartRow {
            name: "sound::Provider / Region",
            role: "div",
            desc: "Shares SoundContext and metadata attrs.",
        },
        PartRow {
            name: "sound::Toggle",
            role: "button",
            desc: "Accessible aria-pressed mute toggle.",
        },
    ],
    props: &[PropRow {
        name: "default_profile",
        ty: "SoundProfile",
        default: "Subtle",
        desc: "Subtle, Crisp, or Muted.",
    }],
    variants_info: &[
        PropRow {
            name: "SoundProfile",
            ty: "enum",
            default: "Subtle",
            desc: "Subtle | Crisp | Muted",
        },
        PropRow {
            name: "SoundEvent",
            ty: "enum",
            default: "required",
            desc: "Click | Success | Error | Notify",
        },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-sound-enabled / data-sound-profile",
        values: "true|false / subtle|crisp|muted",
        target: "sound-provider",
        desc: "Audio state tokens.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "sound-toggle",
        behavior: "Toggles enabled/muted state.",
    }],
    a11y_notes: "Disabled by default so audio never surprises users; uses aria-pressed on toggle.",
};

pub const SPINNER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Spinner",
    description: "Accessible indeterminate loading spinner exposing role=\"status\" and honoring prefers-reduced-motion.",
    badge: Some("Status"),
    styled_code: r#"use adoreka_kit::ui::spinner;
use dioxus::prelude::*;

#[component]
pub fn LoadingSpinner() -> Element {
    rsx! { spinner::Root { label: "Loading workspace…".to_owned() } }
}"#,
    headless_code: r#"use adoreka_kit::ui::spinner;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSpinner() -> Element {
    rsx! { spinner::Root { label: "Loading".to_owned() } }
}"#,
    anatomy: "spinner::Root { label }",
    parts: &[PartRow {
        name: "spinner::Root",
        role: "status",
        desc: "Screen-reader labelled spinner indicator.",
    }],
    props: &[PropRow {
        name: "label",
        ty: "String",
        default: "\"Loading\"",
        desc: "Accessible aria-label.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "spinner",
        target: "span",
        desc: "Spinner slot.",
    }],
    keys: &[],
    a11y_notes: "Animation halts automatically under prefers-reduced-motion: reduce.",
};

pub const THEME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Theme Provider",
    description: "Headless theme context managing Light, Dark, and System color modes via data-theme and use_theme().",
    badge: Some("3 modes"),
    styled_code: r#"use adoreka_kit::ui::theme::{self, ThemeMode};
use dioxus::prelude::*;

#[component]
pub fn AppThemeProvider() -> Element {
    rsx! {
        theme::Provider { default_mode: ThemeMode::System,
            theme::Toggle { cycle: true, "Switch Theme" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::theme::{self, ThemeMode};
use dioxus::prelude::*;

#[component]
pub fn HeadlessTheme() -> Element {
    rsx! { theme::Provider { default_mode: ThemeMode::System, theme::Toggle { cycle: true, "Theme" } } }
}"#,
    anatomy: "theme::Provider { default_mode, Toggle { cycle } }",
    parts: &[
        PartRow {
            name: "theme::Provider",
            role: "div",
            desc: "Provides ThemeContext and emits data-theme.",
        },
        PartRow {
            name: "theme::Toggle",
            role: "button",
            desc: "Toggles Light/Dark or cycles all 3 modes.",
        },
    ],
    props: &[PropRow {
        name: "cycle",
        ty: "bool",
        default: "false",
        desc: "Cycles Light → Dark → System when true.",
    }],
    variants_info: &[PropRow {
        name: "ThemeMode",
        ty: "enum",
        default: "System",
        desc: "Light | Dark | System",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-theme",
        values: "light | dark | system",
        target: "theme-provider/toggle",
        desc: "Active theme mode.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "theme-toggle",
        behavior: "Switches active theme mode.",
    }],
    a11y_notes: "Default aria-label describes color theme switching clearly.",
};
