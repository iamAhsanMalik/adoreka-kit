//! Static API specs for Feedback & Status (part 2b: `ThemeToggle`, Toast).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const THEME_TOGGLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Theme Toggle",
    description: "Controlled or uncontrolled color-scheme switcher offering Icon, Pill, and 3-option Segmented variants.",
    badge: Some("3 vars"),
    styled_code: r"use adoreka_kit::ui::theme::ThemeMode;
use adoreka_kit::ui::theme_toggle::{ThemeToggle, ThemeToggleVariant};
use dioxus::prelude::*;

#[component]
pub fn SegmentedThemeToggle() -> Element {
    let mut mode = use_signal(|| ThemeMode::System);
    rsx! {
        ThemeToggle {
            toggle_variant: ThemeToggleVariant::Segmented,
            mode: Some(*mode.read()),
            on_change: move |next| mode.set(next),
        }
    }
}",
    headless_code: r"use adoreka_kit::ui::theme_toggle::{ThemeToggle, ThemeToggleVariant};
use dioxus::prelude::*;

#[component]
pub fn HeadlessThemeToggle() -> Element {
    rsx! { ThemeToggle { toggle_variant: ThemeToggleVariant::Pill, on_change: move |_| {} } }
}",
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
    styled_code: r#"use adoreka_kit::ui::toast::{self, ToastPosition, ToastType, ToastVariant};
use dioxus::prelude::*;

#[component]
pub fn SavedToast() -> Element {
    rsx! {
        toast::Provider { position: ToastPosition::BottomRight,
            toast::List {
                toast::Root { toast_type: ToastType::Success, variant: ToastVariant::Subtle,
                    toast::Title { "Changes saved" }
                    toast::Description { "Your workspace settings are live." }
                    toast::Action { "Undo" }
                    toast::Close { "×" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::toast::{self, ToastPosition, ToastType, ToastVariant};
use dioxus::prelude::*;

#[component]
pub fn HeadlessToast() -> Element {
    rsx! {
        toast::Provider { position: ToastPosition::BottomRight,
            toast::List {
                toast::Root { toast_type: ToastType::Success, variant: ToastVariant::Subtle,
                    toast::Title { "Saved" }
                }
            }
        }
    }
}"#,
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
