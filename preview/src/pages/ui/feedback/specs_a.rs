//! Static API specs for Feedback & Status (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ALERT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Alert",
    description: "Semantic role=\"alert\" callout banner supporting 5 severities: Default, Info, Success, Warning, and Destructive.",
    badge: Some("5 vars"),
    styled_code: "use adoreka_kit::ui::alert::{self, AlertVariant};\nrsx! { alert::Root { variant: AlertVariant::Warning, alert::Title { \"Notice\" } alert::Description { \"Quota near limit.\" } } }",
    headless_code: "// Works unstyled with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::empty_state::EmptyState;\nrsx! { EmptyState { title: \"No results\".into(), description: \"Try another filter.\".into(), compact: false } }",
    headless_code: "// Emits role=\"status\" with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::loading_state::*;\nrsx! { LoadingState { label: \"Loading…\".into() } Skeleton { width: \"100%\".into(), height: \"1rem\".into() } }",
    headless_code: "// Pure semantic aria-busy status + aria-hidden placeholders.",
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

pub const METER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Meter",
    description: "Scalar measurement indicator exposing WAI-ARIA role=\"meter\" with clamped min/max bounds and formatted percentage readout.",
    badge: Some("Scalar"),
    styled_code: "use adoreka_kit::ui::meter;\nrsx! { meter::Root { value: 64.0, min: 0.0, max: 100.0, meter::Label { \"Disk\" } meter::Value {} meter::Track { meter::Indicator {} } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "meter::Root { Label {} Value {} Track { Indicator {} } }",
    parts: &[
        PartRow {
            name: "meter::Root",
            role: "meter",
            desc: "Clamps value and computes percentage.",
        },
        PartRow {
            name: "meter::Label / Value / Track / Indicator",
            role: "span/div",
            desc: "Linked label and scaled fill bar.",
        },
    ],
    props: &[PropRow {
        name: "value / min / max",
        ty: "f64",
        default: "required / 0 / 100",
        desc: "Scalar reading and bounds.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "meter | -label | -value | -track | -indicator",
        target: "all parts",
        desc: "Meter slots.",
    }],
    keys: &[],
    a11y_notes: "Automatically links Label to Root via aria-labelledby and sets aria-value* bounds.",
};

pub const NOTIFICATIONS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Notifications",
    description: "Accessible notification bell popover with unread count badge, Info/Success/Warning/Error kinds, mark-all-read, and footer CTA.",
    badge: Some("4 kinds"),
    styled_code: "use adoreka_kit::ui::notifications::*;\nrsx! { NotificationPopover { items, on_mark_all_read, on_select } }",
    headless_code: "// Same API without AdorekaStyles.",
    anatomy: "NotificationPopover { items: Vec<NotificationItem>, default_open, footer_label, on_mark_all_read, on_select }",
    parts: &[PartRow {
        name: "NotificationPopover",
        role: "button/region",
        desc: "Bell trigger with live unread count and list.",
    }],
    props: &[PropRow {
        name: "items",
        ty: "Vec<NotificationItem>",
        default: "required",
        desc: "Records with id, title, time, kind, unread.",
    }],
    variants_info: &[PropRow {
        name: "NotificationKind",
        ty: "enum",
        default: "Info",
        desc: "Info | Success | Warning | Error",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-kind / data-unread",
        values: "info | success | warning | error",
        target: "notification-item",
        desc: "Kind and unread markers.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "notification-popover",
        behavior: "Closes notification panel.",
    }],
    a11y_notes: "Trigger aria-label dynamically announces the exact unread notification count.",
};

pub const PROGRESS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Progress",
    description: "Determinate, complete, and indeterminate progress bar exposing role=\"progressbar\", state tokens, and scaled indicator.",
    badge: Some("Det/Indet"),
    styled_code: "use adoreka_kit::ui::progress;\nrsx! { progress::Root { value: Some(64.0), max: 100.0, progress::Indicator {} } }",
    headless_code: "// Omit AdorekaStyles for raw role=\"progressbar\".",
    anatomy: "progress::Root { value: Option<f64>, max, Indicator {} }",
    parts: &[
        PartRow {
            name: "progress::Root",
            role: "progressbar",
            desc: "Manages loading/complete/indeterminate state.",
        },
        PartRow { name: "progress::Indicator", role: "div", desc: "Width-scaled fill element." },
    ],
    props: &[PropRow {
        name: "value",
        ty: "Option<f64>",
        default: "None",
        desc: "None renders indeterminate state.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "indeterminate | loading | complete",
        target: "progress/indicator",
        desc: "Progress phase.",
    }],
    keys: &[],
    a11y_notes: "Omits aria-valuenow when indeterminate per WAI-ARIA specification.",
};
