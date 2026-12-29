//! Static API specs for Layout & Shell (part 1: first 7 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ACCORDION_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Accordion",
    description: "Single- or multi-expand accordion with optional collapsible lock, orientation axis, and roving Arrow navigation.",
    badge: Some("S / M"),
    styled_code: r#"use adoreka_kit::ui::accordion;
use dioxus::prelude::*;

#[component]
pub fn FaqAccordion() -> Element {
    rsx! {
        accordion::Root { allow_multiple_open: false,
            accordion::Item { index: 0,
                accordion::Header { accordion::Trigger { "Is adoreka-kit headless?" } }
                accordion::Content { "Yes — zero mandatory CSS, full WAI-ARIA behavior." }
            }
            accordion::Item { index: 1,
                accordion::Header { accordion::Trigger { "Does it work on Blitz?" } }
                accordion::Content { "Yes — pure Rust with documented native parity." }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::accordion;
use dioxus::prelude::*;

#[component]
pub fn HeadlessAccordion() -> Element {
    rsx! {
        accordion::Root { allow_multiple_open: false,
            accordion::Item { index: 0,
                accordion::Header { accordion::Trigger { "Section 1" } }
                accordion::Content { "Body" }
            }
        }
    }
}"#,
    anatomy: "accordion::Root { Item { Header { Trigger {} } Content (Panel) {} } }",
    parts: &[
        PartRow {
            name: "accordion::Root / Item",
            role: "div",
            desc: "Tracks expanded indices and orientation.",
        },
        PartRow {
            name: "accordion::Header / Trigger / Content",
            role: "h3/button/region",
            desc: "Semantic disclosure parts.",
        },
    ],
    props: &[
        PropRow {
            name: "allow_multiple_open",
            ty: "bool",
            default: "false",
            desc: "Permits multiple open panels.",
        },
        PropRow {
            name: "collapsible",
            ty: "bool",
            default: "true",
            desc: "Allows closing last open item.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open / data-orientation",
        values: "open|closed",
        target: "accordion-item",
        desc: "State tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Home / End",
        scope: "accordion-trigger",
        behavior: "Moves focus between triggers.",
    }],
    a11y_notes: "Links triggers and regions via aria-controls and aria-labelledby.",
};

pub const APP_SHELL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "App Shell",
    description: "Full-application structural frame hosting sidebar, topbar, main, mobile bottom nav, RTL dir, and full_bleed modes.",
    badge: Some("Frame"),
    styled_code: r#"use adoreka_kit::ui::app_shell::AppShell;
use dioxus::prelude::*;

#[component]
pub fn WorkspaceShell() -> Element {
    rsx! {
        AppShell {
            sidebar: rsx! { nav { "Sidebar" } },
            topbar: rsx! { header { "Topbar" } },
            main { "Main dashboard content" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::app_shell::AppShell;
use dioxus::prelude::*;

#[component]
pub fn HeadlessAppShell() -> Element {
    rsx! { AppShell { sidebar: rsx! { "Nav" }, topbar: rsx! { "Header" }, "Content" } }
}"#,
    anatomy: "AppShell { sidebar?, topbar?, bottom_nav?, rtl, full_bleed, mobile_menu_open, children }",
    parts: &[PartRow {
        name: "AppShell",
        role: "aside/main",
        desc: "Application landmarks and mobile overlay backdrop.",
    }],
    props: &[
        PropRow {
            name: "rtl / full_bleed",
            ty: "bool",
            default: "false",
            desc: "RTL direction and edge-to-edge padding toggle.",
        },
        PropRow {
            name: "mobile_menu_open",
            ty: "bool",
            default: "false",
            desc: "Shows mobile drawer backdrop.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-rtl / data-full-bleed / data-mobile-menu-open",
        values: "present",
        target: "app-shell",
        desc: "Layout flags.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "app-shell-backdrop",
        behavior: "Closes mobile sidebar overlay.",
    }],
    a11y_notes: "Provides labelled <aside> and <main> landmarks natively.",
};

pub const ASPECT_RATIO_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Aspect Ratio",
    description: "Responsive container locking media proportions via CSS aspect-ratio (sanitizes non-finite/non-positive values to 1.0).",
    badge: Some("Ratio"),
    styled_code: r#"use adoreka_kit::ui::aspect_ratio;
use dioxus::prelude::*;

#[component]
pub fn MediaFrame() -> Element {
    rsx! {
        aspect_ratio::Root { ratio: 16.0 / 9.0,
            div { class: "w-full h-full flex items-center justify-center rounded-lg border", "16:9 Media" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::aspect_ratio;
use dioxus::prelude::*;

#[component]
pub fn HeadlessAspectRatio() -> Element {
    rsx! { aspect_ratio::Root { ratio: 16.0 / 9.0, div { "16:9" } } }
}"#,
    anatomy: "aspect_ratio::Root { ratio: f64, children }",
    parts: &[PartRow {
        name: "aspect_ratio::Root",
        role: "div",
        desc: "Responsive aspect-locked wrapper.",
    }],
    props: &[PropRow { name: "ratio", ty: "f64", default: "1.0", desc: "Width / height ratio." }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "aspect-ratio",
        target: "div",
        desc: "Container slot.",
    }],
    keys: &[],
    a11y_notes: "Pure layout wrapper; always ensure child images supply alt text.",
};

pub const COLLAPSIBLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Collapsible",
    description: "Single expandable disclosure control supporting controlled/uncontrolled state and optional keep_mounted DOM retention.",
    badge: Some("ARIA"),
    styled_code: r#"use adoreka_kit::ui::collapsible;
use dioxus::prelude::*;

#[component]
pub fn DetailsCollapsible() -> Element {
    rsx! {
        collapsible::Root { open: None, default_open: true,
            collapsible::Trigger { "Show details" }
            collapsible::Content { "Pure-Rust Dioxus 0.8 disclosure panel." }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::collapsible;
use dioxus::prelude::*;

#[component]
pub fn HeadlessCollapsible() -> Element {
    rsx! {
        collapsible::Root { open: None, default_open: false,
            collapsible::Trigger { "Toggle" }
            collapsible::Content { "Body" }
        }
    }
}"#,
    anatomy: "collapsible::Root { Trigger {} Content (Panel) {} }",
    parts: &[
        PartRow {
            name: "collapsible::Root / Trigger",
            role: "button",
            desc: "State and disclosure button.",
        },
        PartRow {
            name: "collapsible::Content (Panel)",
            role: "div",
            desc: "Controlled content panel.",
        },
    ],
    props: &[PropRow {
        name: "keep_mounted",
        ty: "bool",
        default: "false",
        desc: "Keeps DOM mounted via hidden attribute.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open / data-closed",
        values: "open|closed",
        target: "collapsible",
        desc: "Visibility flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "collapsible-trigger",
        behavior: "Toggles panel visibility.",
    }],
    a11y_notes: "Sets aria-expanded and aria-controls automatically.",
};
