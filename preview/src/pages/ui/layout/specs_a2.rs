//! Static API specs for Layout & Shell (part 1b: Dock, `GridLayout`, `PageHeader`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const DOCK_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Dock",
    description: "IDE-style dockable workspace panes with tabs, zoom/close controls, and pure-Rust encode_layout/decode_layout helpers.",
    badge: Some("H / V"),
    styled_code: r#"use adoreka_kit::ui::dock;
use dioxus::prelude::*;

#[component]
pub fn IdeDock() -> Element {
    rsx! {
        dock::Root {
            dock::Split {
                dock::Pane { id: "left".to_owned(),
                    dock::Header {
                        dock::TabList { dock::Tab { active: true, "Explorer" } dock::Tab { "Outline" } }
                        dock::CloseButton { "×" }
                    }
                    dock::Panel { "Explorer pane body." }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::dock;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDock() -> Element {
    rsx! {
        dock::Root {
            dock::Split {
                dock::Pane { id: "main".to_owned(),
                    dock::Header { dock::TabList { dock::Tab { active: true, "Tab" } } }
                    dock::Panel { "Body" }
                }
            }
        }
    }
}"#,
    anatomy: "dock::Root { Split { Pane { Header { TabList { Tab {} } ZoomButton {} CloseButton {} } Panel {} } } }",
    parts: &[
        PartRow {
            name: "dock::Root / Split / Pane / Header",
            role: "div/section",
            desc: "Layout tree containers.",
        },
        PartRow {
            name: "dock::TabList / Tab / Panel / ZoomButton / CloseButton",
            role: "tablist/tab/tabpanel/button",
            desc: "Pane tabs and actions.",
        },
    ],
    props: &[PropRow {
        name: "Split::orientation",
        ty: "DockOrientation",
        default: "Horizontal",
        desc: "Horizontal or Vertical split.",
    }],
    variants_info: &[PropRow {
        name: "DockOrientation",
        ty: "enum",
        default: "Horizontal",
        desc: "Horizontal | Vertical",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-orientation / data-active",
        values: "horizontal|vertical",
        target: "dock-split/tab",
        desc: "Axis and active tab.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "dock-tab / zoom / close",
        behavior: "Selects tab or toggles pane state.",
    }],
    a11y_notes: "ZoomButton toggles aria-pressed and switches accessible label between Maximize/Restore pane.",
};

pub const GRID_LAYOUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Grid Layout",
    description: "12-column (configurable) CSS-grid dashboard container with pure-Rust clamp/nudge/resize rectangle helpers and accessible handles.",
    badge: Some("12-col"),
    styled_code: r#"use adoreka_kit::ui::grid_layout::{self, GridItemRect};
use dioxus::prelude::*;

#[component]
pub fn DashboardGrid() -> Element {
    rsx! {
        grid_layout::Root { columns: 12,
            grid_layout::Item { rect: GridItemRect::new(0, 0, 8, 1),
                span { "Span 8 cols" }
                grid_layout::Handle { aria_label: "Drag", "Drag" }
                grid_layout::ResizeHandle { aria_label: "Resize", "Resize" }
            }
            grid_layout::Item { rect: GridItemRect::new(8, 0, 4, 1), "Span 4 cols" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::grid_layout::{self, GridItemRect};
use dioxus::prelude::*;

#[component]
pub fn HeadlessGridLayout() -> Element {
    rsx! {
        grid_layout::Root { columns: 12,
            grid_layout::Item { rect: GridItemRect::new(0, 0, 6, 1), "Widget" }
        }
    }
}"#,
    anatomy: "grid_layout::Root { columns, Item { rect: GridItemRect, Handle {} ResizeHandle {} } }",
    parts: &[
        PartRow {
            name: "grid_layout::Root / Item",
            role: "div",
            desc: "Grid container and placed widget cell.",
        },
        PartRow {
            name: "grid_layout::Handle / ResizeHandle",
            role: "button",
            desc: "Keyboard/pointer move and resize buttons.",
        },
    ],
    props: &[PropRow {
        name: "columns / rect",
        ty: "usize / GridItemRect",
        default: "12 / required",
        desc: "Column count and cell placement.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-columns",
        values: "integer",
        target: "grid-layout",
        desc: "Active grid columns.",
    }],
    keys: &[KeyRow {
        key: "Focus / Enter",
        scope: "grid-layout-handle / resize",
        behavior: "Accessible move/resize affordances.",
    }],
    a11y_notes: "Move and resize handles are semantic <button> elements with descriptive aria-labels.",
};

pub const PAGE_HEADER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Page Header",
    description: "Semantic <header> landmark supporting Standard, Compact, and Hero variants, breadcrumbs, back button, badge, and action slots.",
    badge: Some("3 vars"),
    styled_code: r#"use adoreka_kit::ui::page_header::{HeaderBreadcrumb, PageHeader, PageHeaderVariant};
use dioxus::prelude::*;

#[component]
pub fn OverviewHeader() -> Element {
    rsx! {
        PageHeader {
            variant: PageHeaderVariant::Standard,
            bordered: true,
            breadcrumbs: vec![HeaderBreadcrumb::new("home", "Home"), HeaderBreadcrumb::new("ui", "UI")],
            title: "Overview".to_owned(),
            badge: Some("v0.1".to_owned()),
            description: "Manage workspace resources.".to_owned(),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::page_header::{PageHeader, PageHeaderVariant};
use dioxus::prelude::*;

#[component]
pub fn HeadlessPageHeader() -> Element {
    rsx! { PageHeader { variant: PageHeaderVariant::Standard, title: "Overview".to_owned() } }
}"#,
    anatomy: "PageHeader { variant, breadcrumbs, on_back, icon, title, badge, description, center, actions, children }",
    parts: &[PartRow {
        name: "PageHeader",
        role: "header/nav/h1",
        desc: "Structured page heading region.",
    }],
    props: &[PropRow {
        name: "variant",
        ty: "PageHeaderVariant",
        default: "Standard",
        desc: "Standard, Compact, or Hero.",
    }],
    variants_info: &[PropRow {
        name: "PageHeaderVariant",
        ty: "enum",
        default: "Standard",
        desc: "Standard | Compact | Hero",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-variant / data-bordered / data-sticky",
        values: "standard|compact|hero",
        target: "page-header",
        desc: "Layout tokens.",
    }],
    keys: &[],
    a11y_notes: "Marks current breadcrumb via aria-current=\"page\" and back button with aria-label.",
};
