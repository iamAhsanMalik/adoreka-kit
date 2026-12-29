//! Static API specs for Layout & Shell (part 2: remaining 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const RESIZABLE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Resizable",
    description: "Keyboard-accessible split-pane layout with horizontal/vertical orientation, min/max clamping, and role=\"separator\" drag handle.",
    badge: Some("H / V"),
    styled_code: r#"use adoreka_kit::ui::resizable::{self, Orientation};
use dioxus::prelude::*;

#[component]
pub fn SplitPane() -> Element {
    rsx! {
        resizable::Group { orientation: Orientation::Horizontal,
            resizable::Panel { primary: true, "Left pane" }
            resizable::Handle {}
            resizable::Panel { "Right pane" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::resizable::{self, Orientation};
use dioxus::prelude::*;

#[component]
pub fn HeadlessResizable() -> Element {
    rsx! {
        resizable::Group { orientation: Orientation::Horizontal,
            resizable::Panel { primary: true, "Left" }
            resizable::Handle {}
            resizable::Panel { "Right" }
        }
    }
}"#,
    anatomy: "resizable::Group { Panel { primary } Handle {} Panel {} }",
    parts: &[
        PartRow {
            name: "resizable::Group / Panel",
            role: "div",
            desc: "Flex split container and panels.",
        },
        PartRow {
            name: "resizable::Handle",
            role: "separator",
            desc: "Focusable arrow-key split handle.",
        },
    ],
    props: &[PropRow {
        name: "default_size / min_size / max_size",
        ty: "f64",
        default: "50 / 15 / 85",
        desc: "Primary panel percentage bounds.",
    }],
    variants_info: &[PropRow {
        name: "Orientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-primary",
        values: "horizontal|vertical",
        target: "resizable-group/panel",
        desc: "Axis and primary panel.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys",
        scope: "resizable-handle",
        behavior: "Steps split percentage within bounds.",
    }],
    a11y_notes: "Handle emits role=\"separator\", aria-orientation, aria-valuemin, aria-valuemax, and aria-valuenow.",
};

pub const SCROLL_AREA_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Scroll Area",
    description: "Scrollable overflow container supporting Vertical, Horizontal, and Both axes plus Auto/Always/Hidden scrollbar policies.",
    badge: Some("3 dirs"),
    styled_code: r#"use adoreka_kit::ui::scroll_area::{self, ScrollDirection, ScrollType};
use dioxus::prelude::*;

#[component]
pub fn VerticalScrollList() -> Element {
    rsx! {
        scroll_area::Root {
            direction: ScrollDirection::Vertical,
            scroll_type: ScrollType::Auto,
            style: "max-height: 120px;",
            for i in 1..=10 { div { key: "{i}", "Row {i}" } }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::scroll_area::{self, ScrollDirection, ScrollType};
use dioxus::prelude::*;

#[component]
pub fn HeadlessScrollArea() -> Element {
    rsx! {
        scroll_area::Root { direction: ScrollDirection::Vertical, scroll_type: ScrollType::Auto,
            div { "Scrollable content" }
        }
    }
}"#,
    anatomy: "scroll_area::Root { direction, scroll_type, always_show_scrollbars, children }",
    parts: &[PartRow {
        name: "scroll_area::Root",
        role: "div",
        desc: "Overflow viewport container.",
    }],
    props: &[PropRow {
        name: "direction / scroll_type",
        ty: "ScrollDirection / ScrollType",
        default: "Both / Auto",
        desc: "Axis and scrollbar policy.",
    }],
    variants_info: &[
        PropRow {
            name: "ScrollDirection",
            ty: "enum",
            default: "Both",
            desc: "Vertical | Horizontal | Both",
        },
        PropRow { name: "ScrollType", ty: "enum", default: "Auto", desc: "Auto | Always | Hidden" },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-direction / data-scroll-type",
        values: "vertical|horizontal|both",
        target: "scroll-area",
        desc: "Scroll config tokens.",
    }],
    keys: &[],
    a11y_notes: "Add tabindex=\"0\" when a scrollable region contains no interactive elements (WCAG 2.1.1).",
};

pub const SEPARATOR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Separator",
    description: "Horizontal or vertical divider switching cleanly between semantic role=\"separator\" and decorative role=\"none\".",
    badge: Some("H / V"),
    styled_code: r"use adoreka_kit::ui::separator;
use dioxus::prelude::*;

#[component]
pub fn SectionDividers() -> Element {
    rsx! {
        separator::Root { horizontal: true, decorative: false }
        separator::Root { horizontal: false, decorative: true }
    }
}",
    headless_code: r"use adoreka_kit::ui::separator;
use dioxus::prelude::*;

#[component]
pub fn HeadlessSeparator() -> Element {
    rsx! { separator::Root { horizontal: true, decorative: false } }
}",
    anatomy: "separator::Root { horizontal, decorative }",
    parts: &[PartRow {
        name: "separator::Root",
        role: "separator|none",
        desc: "Structural or decorative rule.",
    }],
    props: &[PropRow {
        name: "horizontal / decorative",
        ty: "bool",
        default: "true / false",
        desc: "Axis and ARIA role switch.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation",
        values: "horizontal | vertical",
        target: "separator",
        desc: "Divider axis.",
    }],
    keys: &[],
    a11y_notes: "Omits aria-orientation when decorative=true (role=\"none\").",
};
