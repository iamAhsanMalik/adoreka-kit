//! Static API specs for Feedback & Status (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ALERT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Alert",
    description: "Semantic role=\"alert\" callout banner supporting 5 severities: Default, Info, Success, Warning, and Destructive.",
    badge: Some("5 vars"),
    styled_code: r#"use adoreka_kit::ui::alert::{self, AlertVariant};
use dioxus::prelude::*;

#[component]
pub fn QuotaAlert() -> Element {
    rsx! {
        alert::Root { variant: AlertVariant::Warning,
            alert::Title { "Quota Notice" }
            alert::Description { "You have used 82% of your monthly API quota." }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::alert::{self, AlertVariant};
use dioxus::prelude::*;

#[component]
pub fn HeadlessAlert() -> Element {
    rsx! {
        alert::Root { variant: AlertVariant::Info,
            alert::Title { "Notice" }
            alert::Description { "Quota near limit." }
        }
    }
}"#,
    anatomy: "alert::Root { variant, Title {} Description {} }",
    parts: &[
        PartRow { name: "alert::Root", role: "alert", desc: "Status/error banner container." },
        PartRow {
            name: "alert::Title / Description",
            role: "div",
            desc: "Banner heading and body.",
        },
    ],
    props: &[PropRow {
        name: "variant",
        ty: "AlertVariant",
        default: "Default",
        desc: "Visual severity tone.",
    }],
    variants_info: &[PropRow {
        name: "AlertVariant",
        ty: "enum",
        default: "Default",
        desc: "Default | Destructive | Warning | Success | Info",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-variant",
        values: "default | destructive | warning | success | info",
        target: "alert",
        desc: "Severity styling token.",
    }],
    keys: &[],
    a11y_notes: "Announces urgent messages via role=\"alert\".",
};

pub const EMPTY_STATE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Empty State",
    description: "Semantic zero-data placeholder displaying optional icon, title, description, CTA button, and compact density variant.",
    badge: Some("Status"),
    styled_code: r#"use adoreka_kit::ui::empty_state::EmptyState;
use dioxus::prelude::*;

#[component]
pub fn DatasetsEmptyState() -> Element {
    rsx! {
        EmptyState {
            title: "No datasets yet".to_owned(),
            description: "Upload a CSV or JSON file to start exploring.".to_owned(),
            compact: false,
            action: rsx! { button { "Upload dataset" } },
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::empty_state::EmptyState;
use dioxus::prelude::*;

#[component]
pub fn HeadlessEmptyState() -> Element {
    rsx! { EmptyState { title: "No results".to_owned(), description: "Try another filter.".to_owned(), compact: false } }
}"#,
    anatomy: "EmptyState { title, description?, icon?, action?, compact }",
    parts: &[PartRow { name: "EmptyState", role: "status", desc: "Centered status container." }],
    props: &[PropRow {
        name: "compact",
        ty: "bool",
        default: "false",
        desc: "Tightens padding for sidebars/drawers.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-compact",
        values: "present",
        target: "empty-state",
        desc: "Compact mode marker.",
    }],
    keys: &[],
    a11y_notes: "Announces empty state changes via role=\"status\" and hides decorative icons.",
};

pub const LOADING_STATE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Loading & Skeleton",
    description: "Polite aria-busy LoadingState announcement paired with decorative animated Skeleton placeholders honoring prefers-reduced-motion.",
    badge: Some("Busy"),
    styled_code: r#"use adoreka_kit::ui::loading_state::{LoadingState, Skeleton};
use dioxus::prelude::*;

#[component]
pub fn TelemetryLoading() -> Element {
    rsx! {
        LoadingState { label: "Syncing telemetry…".to_owned(), compact: false }
        Skeleton { width: "100%".to_owned(), height: "1rem".to_owned(), rounded: true }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::loading_state::{LoadingState, Skeleton};
use dioxus::prelude::*;

#[component]
pub fn HeadlessLoading() -> Element {
    rsx! {
        LoadingState { label: "Loading…".to_owned() }
        Skeleton { width: "100%".to_owned(), height: "1rem".to_owned() }
    }
}"#,
    anatomy: "LoadingState { label, compact }  |  Skeleton { width?, height?, rounded }",
    parts: &[
        PartRow { name: "LoadingState", role: "status", desc: "Polite live loading readout." },
        PartRow { name: "Skeleton", role: "aria-hidden", desc: "Placeholder block/circle." },
    ],
    props: &[PropRow {
        name: "rounded",
        ty: "bool",
        default: "false",
        desc: "Renders circular/pill skeleton.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-compact / data-rounded",
        values: "present",
        target: "loading-state/skeleton",
        desc: "Visual variants.",
    }],
    keys: &[],
    a11y_notes: "Skeleton animation stops under prefers-reduced-motion: reduce (WCAG 2.3.3).",
};
