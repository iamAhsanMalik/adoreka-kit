//! Static API specs for Feedback & Status (part 2: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SOUND_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Sound Feedback",
    description: "Zero-eval UI sound cue context supporting Subtle, Crisp, and Muted presets, sanitized SoundTuner bounds, and accessible mute toggle.",
    badge: Some("Audio"),
    styled_code: "use adoreka_kit::ui::sound::{self, SoundEvent, SoundProfile};\nrsx! { sound::Provider { default_profile: SoundProfile::Subtle, sound::Toggle { \"Sound\" } } }",
    headless_code: "// Pure Rust state context (zero document::eval).",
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
    styled_code: "use adoreka_kit::ui::spinner;\nrsx! { spinner::Root { label: \"Loading\" } }",
    headless_code: "// Emits role=\"status\" span with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::theme::{self, ThemeMode};\nrsx! { theme::Provider { default_mode: ThemeMode::System, theme::Toggle { cycle: true, \"Theme\" } } }",
    headless_code: "// Pure data-theme state provider.",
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

pub const THEME_TOGGLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Theme Toggle",
    description: "Controlled or uncontrolled color-scheme switcher offering Icon, Pill, and 3-option Segmented variants.",
    badge: Some("3 vars"),
    styled_code: "use adoreka_kit::ui::theme_toggle::*;\nrsx! { ThemeToggle { toggle_variant: ThemeToggleVariant::Segmented, on_change } }",
    headless_code: "// Works unstyled or with AdorekaStyles.",
    anatomy: "ThemeToggle { mode?, default_mode, toggle_variant, show_label, on_change }",
    parts: &[PartRow {
        name: "ThemeToggle",
        role: "button|group",
        desc: "Single button or 3-option mode group.",
    }],
    props: &[PropRow {
        name: "toggle_variant",
        ty: "ThemeToggleVariant",
        default: "Icon",
        desc: "Icon, Pill, or Segmented.",
    }],
    variants_info: &[PropRow {
        name: "ThemeToggleVariant",
        ty: "enum",
        default: "Icon",
        desc: "Icon | Pill | Segmented",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-variant / data-mode / data-active",
        values: "icon | pill | segmented",
        target: "theme-toggle",
        desc: "Layout and active mode.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "theme-toggle",
        behavior: "Selects or cycles color mode.",
    }],
    a11y_notes: "Segmented mode uses role=\"group\" with aria-pressed on each candidate option.",
};

pub const TOAST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Toast",
    description: "Live-region toast notification system supporting 5 severities, 3 emphasis variants, 6 viewport positions, and use_toast() queue.",
    badge: Some("5 types"),
    styled_code: "use adoreka_kit::ui::toast::{self, ToastPosition, ToastType, ToastVariant};\nrsx! { toast::Provider { position: ToastPosition::BottomRight, toast::List { toast::Root { toast_type: ToastType::Success, variant: ToastVariant::Subtle, toast::Title { \"Saved\" } } } } }",
    headless_code: "// Omit AdorekaStyles for raw role=\"status\"/\"alert\" toasts.",
    anatomy: "toast::Provider { List { Root { Title {} Description {} Action {} Close {} } } }",
    parts: &[
        PartRow {
            name: "toast::Provider / List",
            role: "region",
            desc: "Toast queue context and polite live region.",
        },
        PartRow {
            name: "toast::Root / Title / Description / Action / Close",
            role: "status|alert/button",
            desc: "Notification surface and actions.",
        },
    ],
    props: &[
        PropRow {
            name: "toast_type / variant",
            ty: "ToastType / ToastVariant",
            default: "Info / Default",
            desc: "Severity and emphasis.",
        },
        PropRow {
            name: "position",
            ty: "ToastPosition",
            default: "BottomRight",
            desc: "Viewport anchor corner.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "ToastType",
            ty: "enum",
            default: "Info",
            desc: "Success | Error | Warning | Info | Loading",
        },
        PropRow {
            name: "ToastVariant",
            ty: "enum",
            default: "Default",
            desc: "Default | Solid | Subtle",
        },
        PropRow {
            name: "ToastPosition",
            ty: "enum",
            default: "BottomRight",
            desc: "TopLeft | TopCenter | TopRight | BottomLeft | BottomCenter | BottomRight",
        },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-type / data-variant / data-position",
        values: "success|error|warning|info|loading",
        target: "toast/provider",
        desc: "Style and placement tokens.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "toast-action / toast-close",
        behavior: "Invokes action or dismisses toast.",
    }],
    a11y_notes: "Automatically upgrades ToastType::Error to role=\"alert\" and uses role=\"status\" for all other types.",
};
