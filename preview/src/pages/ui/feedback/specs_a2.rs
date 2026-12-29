//! Static API specs for Feedback & Status (part 1b: Meter, Notifications, Progress).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const METER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Feedback & Status · adoreka-headless",
    title: "Meter",
    description: "Scalar measurement indicator exposing WAI-ARIA role=\"meter\" with clamped min/max bounds and formatted percentage readout.",
    badge: Some("Scalar"),
    styled_code: r#"use adoreka_kit::ui::meter;
use dioxus::prelude::*;

#[component]
pub fn QuotaMeter() -> Element {
    rsx! {
        meter::Root { value: 82.0, min: 0.0, max: 100.0, high: 80.0,
            meter::Label { "API Quota" }
            meter::Value {}
            meter::Track { meter::Indicator {} }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::meter;
use dioxus::prelude::*;

#[component]
pub fn HeadlessMeter() -> Element {
    rsx! {
        meter::Root { value: 38.0, min: 0.0, max: 100.0,
            meter::Label { "Storage Used" }
            meter::Track { meter::Indicator {} }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::notifications::{NotificationItem, NotificationKind, NotificationPopover};
use dioxus::prelude::*;

#[component]
pub fn InboxNotifications() -> Element {
    let items = vec![
        NotificationItem::new("1", "Deploy succeeded", "2m ago").kind(NotificationKind::Success).unread(true),
        NotificationItem::new("2", "Quota at 82%", "14m ago").kind(NotificationKind::Warning).unread(true),
    ];
    rsx! {
        NotificationPopover {
            items,
            on_mark_all_read: move |()| {},
            on_select: move |_id| {},
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::notifications::{NotificationItem, NotificationPopover};
use dioxus::prelude::*;

#[component]
pub fn HeadlessNotifications() -> Element {
    let items = vec![NotificationItem::new("1", "New alert", "now")];
    rsx! { NotificationPopover { items, on_mark_all_read: move |()| {}, on_select: move |_| {} } }
}"#,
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
    styled_code: r"use adoreka_kit::ui::progress;
use dioxus::prelude::*;

#[component]
pub fn UploadProgress() -> Element {
    rsx! {
        progress::Root { value: Some(64.0), max: 100.0, progress::Indicator {} }
        progress::Root { value: None, max: 100.0, progress::Indicator {} }
    }
}",
    headless_code: r"use adoreka_kit::ui::progress;
use dioxus::prelude::*;

#[component]
pub fn HeadlessProgress() -> Element {
    rsx! { progress::Root { value: Some(64.0), max: 100.0, progress::Indicator {} } }
}",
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
