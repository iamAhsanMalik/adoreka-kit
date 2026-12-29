//! Static API specs for Layout & Shell (part 2b: `SidebarFrame`, `StatusBar`, `TopbarFrame`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SIDEBAR_FRAME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Sidebar Frame",
    description: "Grouped <nav> sidebar shell supporting brand, header, sections with badges/icons, collapsed rail state, and footer.",
    badge: Some("Nav"),
    styled_code: r#"use adoreka_kit::ui::sidebar_frame::{SidebarFrame, SidebarNavItem, SidebarNavSection};
use dioxus::prelude::*;

#[component]
pub fn DocsSidebarFrame() -> Element {
    let sections = vec![SidebarNavSection::new("Main", vec![
        SidebarNavItem::new("overview", "Overview").active(true),
        SidebarNavItem::new("charts", "Charts").badge("16"),
    ])];
    rsx! { SidebarFrame { sections, on_navigate: move |_id| {} } }
}"#,
    headless_code: r#"use adoreka_kit::ui::sidebar_frame::{SidebarFrame, SidebarNavItem, SidebarNavSection};
use dioxus::prelude::*;

#[component]
pub fn HeadlessSidebarFrame() -> Element {
    let sections = vec![SidebarNavSection::new("Nav", vec![SidebarNavItem::new("home", "Home")])];
    rsx! { SidebarFrame { sections, on_navigate: move |_| {} } }
}"#,
    anatomy: "SidebarFrame { brand?, header?, sections: Vec<SidebarNavSection>, footer?, collapsed, on_navigate }",
    parts: &[PartRow {
        name: "SidebarFrame",
        role: "navigation",
        desc: "Landmark wrapping grouped nav lists.",
    }],
    props: &[PropRow {
        name: "collapsed",
        ty: "bool",
        default: "false",
        desc: "Emits data-collapsed rail state.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-collapsed / data-active",
        values: "present",
        target: "sidebar-frame/link",
        desc: "Rail and active link flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "sidebar-frame-link",
        behavior: "Triggers on_navigate with item id.",
    }],
    a11y_notes: "Marks active item via aria-current=\"page\" and hides decorative icons.",
};

pub const STATUS_BAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Status Bar",
    description: "Application footer bar exposing role=\"status\" with Start, Center, and End alignment sections and vertical separators.",
    badge: Some("Status"),
    styled_code: r#"use adoreka_kit::ui::status_bar::{self, StatusSectionAlign};
use dioxus::prelude::*;

#[component]
pub fn EditorStatusBar() -> Element {
    rsx! {
        status_bar::Root { aria_label: "Editor status bar",
            status_bar::Section { align: StatusSectionAlign::Start,
                status_bar::Item { "main" }
                status_bar::Separator {}
                status_bar::Item { "0 errors" }
            }
            status_bar::Section { align: StatusSectionAlign::End, status_bar::Item { "UTF-8 · LF" } }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::status_bar::{self, StatusSectionAlign};
use dioxus::prelude::*;

#[component]
pub fn HeadlessStatusBar() -> Element {
    rsx! {
        status_bar::Root {
            status_bar::Section { align: StatusSectionAlign::Start, status_bar::Item { "Ready" } }
        }
    }
}"#,
    anatomy: "status_bar::Root { Section { align, Item {} Separator {} } }",
    parts: &[
        PartRow { name: "status_bar::Root", role: "status", desc: "Footer status region." },
        PartRow {
            name: "status_bar::Section / Item / Separator",
            role: "div/span",
            desc: "Aligned readout groups.",
        },
    ],
    props: &[PropRow {
        name: "Section::align",
        ty: "StatusSectionAlign",
        default: "Start",
        desc: "Start, Center, or End.",
    }],
    variants_info: &[PropRow {
        name: "StatusSectionAlign",
        ty: "enum",
        default: "Start",
        desc: "Start | Center | End",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-align",
        values: "start | center | end",
        target: "status-bar-section",
        desc: "Alignment token.",
    }],
    keys: &[],
    a11y_notes: "Uses <footer> with role=\"status\" for non-intrusive status announcements.",
};

pub const TOPBAR_FRAME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Layout & Shell · adoreka-headless",
    title: "Topbar Frame",
    description: "Application banner header (<header role=\"banner\">) hosting sidebar toggle, switcher, command search trigger, and mobile controls.",
    badge: Some("Banner"),
    styled_code: r#"use adoreka_kit::ui::topbar_frame::TopbarFrame;
use dioxus::prelude::*;

#[component]
pub fn WorkspaceTopbar() -> Element {
    rsx! {
        TopbarFrame {
            left: rsx! { strong { "Workspace" } },
            search_placeholder: "Search docs…".to_owned(),
            on_toggle_sidebar: move |()| {},
            on_open_command_palette: move |()| {},
            right: rsx! { button { "Share" } },
        }
    }
}"#,
    headless_code: r"use adoreka_kit::ui::topbar_frame::TopbarFrame;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTopbar() -> Element {
    rsx! { TopbarFrame { on_toggle_sidebar: move |()| {}, on_open_command_palette: move |()| {} } }
}",
    anatomy: "TopbarFrame { switcher?, left?, center?, right?, on_toggle_sidebar?, on_open_command_palette? }",
    parts: &[PartRow {
        name: "TopbarFrame",
        role: "banner",
        desc: "Header container with left/center/right slots.",
    }],
    props: &[PropRow {
        name: "sidebar_collapsed / hide_mobile_search",
        ty: "bool",
        default: "false",
        desc: "Responsive state flags.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-sidebar-collapsed / data-hide-mobile-search",
        values: "present",
        target: "topbar-frame",
        desc: "Header state flags.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "topbar-frame-search",
        behavior: "Invokes command palette callback.",
    }],
    a11y_notes: "Sidebar toggle binds aria-pressed and switches accessible label dynamically.",
};
