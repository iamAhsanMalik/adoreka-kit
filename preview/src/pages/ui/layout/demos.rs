//! Live interactive demos for all 13 Layout & Shell primitives.

use adoreka_kit::ui::dock::{self, DockOrientation};
use adoreka_kit::ui::grid_layout::{self, GridItemRect};
use adoreka_kit::ui::page_header::{HeaderBreadcrumb, PageHeader, PageHeaderVariant};
use adoreka_kit::ui::resizable::{self, Orientation};
use adoreka_kit::ui::scroll_area::{self, ScrollDirection, ScrollType};
use adoreka_kit::ui::sidebar_frame::{SidebarFrame, SidebarNavItem, SidebarNavSection};
use adoreka_kit::ui::status_bar::{self, StatusSectionAlign};
use adoreka_kit::ui::{accordion, app_shell, aspect_ratio, collapsible, separator, topbar_frame};
use dioxus::prelude::*;

pub fn render_accordion(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(240px, 1fr)); gap: 1rem;",
            accordion::Root { allow_multiple_open: false,
                accordion::Item { index: 0, default_open: true,
                    accordion::Header { accordion::Trigger { "Single Mode: Section 1" } }
                    accordion::Content { "Only one item stays open at a time." }
                }
                accordion::Item { index: 1,
                    accordion::Header { accordion::Trigger { "Single Mode: Section 2" } }
                    accordion::Content { "Opening this closes Section 1." }
                }
            }
            accordion::Root { allow_multiple_open: true,
                accordion::Item { index: 0, default_open: true,
                    accordion::Header { accordion::Trigger { "Multi Mode: Item A" } }
                    accordion::Content { "Multiple items can remain expanded." }
                }
                accordion::Item { index: 1, default_open: true,
                    accordion::Header { accordion::Trigger { "Multi Mode: Item B" } }
                    accordion::Content { "Both A and B stay open." }
                }
            }
        }
    }
}

pub fn render_app_shell(_s: bool) -> Element {
    rsx! {
        app_shell::AppShell {
            style: "border: 1px solid var(--kit-border); border-radius: 8px; overflow: hidden; min-height: 160px;",
            sidebar: rsx! { div { style: "padding: 0.75rem; font-size: 0.75rem;", "Sidebar slot" } },
            topbar: rsx! { div { style: "padding: 0.5rem 0.75rem; border-bottom: 1px solid var(--kit-border); font-size: 0.75rem;", "Topbar slot" } },
            bottom_nav: rsx! { div { style: "padding: 0.5rem 0.75rem; border-top: 1px solid var(--kit-border); font-size: 0.75rem;", "Bottom nav slot" } },
            div { style: "padding: 1rem; font-size: 0.8125rem;", "Main content region inside AppShell." }
        }
    }
}

pub fn render_aspect_ratio(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(160px, 1fr)); gap: 0.75rem;",
            for (lbl, ratio) in [("16:9", 16.0 / 9.0), ("4:3", 4.0 / 3.0), ("1:1", 1.0)] {
                aspect_ratio::Root {
                    key: "{lbl}",
                    ratio,
                    style: "border: 1px solid var(--kit-border); border-radius: 6px; background: var(--kit-surface-subtle); display: flex; align-items: center; justify-content: center; font-size: 0.8125rem;",
                    "{lbl}"
                }
            }
        }
    }
}

pub fn render_collapsible(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            collapsible::Root { open: None, default_open: true,
                collapsible::Trigger { "Toggle Release Notes" }
                collapsible::Content { style: "padding: 0.5rem 0;", "Pure-Rust Dioxus 0.8 disclosure panel." }
            }
            collapsible::Root { open: None, keep_mounted: true,
                collapsible::Trigger { "Keep-Mounted Panel" }
                collapsible::Content { style: "padding: 0.5rem 0;", "Remains in DOM with hidden when closed." }
            }
        }
    }
}

pub fn render_dock(_s: bool) -> Element {
    rsx! {
        dock::Root {
            dock::Split { orientation: DockOrientation::Horizontal,
                dock::Pane { id: "left-pane".to_owned(),
                    dock::Header {
                        dock::TabList {
                            dock::Tab { active: true, "Explorer" }
                            dock::Tab { "Outline" }
                        }
                        dock::ZoomButton { "□" }
                        dock::CloseButton { "×" }
                    }
                    dock::Panel { style: "padding: 0.75rem; font-size: 0.8125rem;", "Left dock pane body." }
                }
                dock::Pane { id: "right-pane".to_owned(),
                    dock::Header {
                        dock::TabList { dock::Tab { active: true, "Preview" } }
                    }
                    dock::Panel { style: "padding: 0.75rem; font-size: 0.8125rem;", "Right dock pane body." }
                }
            }
        }
    }
}

pub fn render_grid_layout(_s: bool) -> Element {
    rsx! {
        grid_layout::Root { columns: 12, style: "gap: 0.5rem;",
            grid_layout::Item {
                rect: GridItemRect::new(0, 0, 8, 1),
                style: "padding: 0.75rem; border: 1px solid var(--kit-border); border-radius: 6px; display: flex; justify-content: space-between; align-items: center;",
                span { "Span 8 cols" }
                div { style: "display: flex; gap: 0.25rem;",
                    grid_layout::Handle { "⋮⋮" }
                    grid_layout::ResizeHandle { "⤢" }
                }
            }
            grid_layout::Item {
                rect: GridItemRect::new(8, 0, 4, 1),
                style: "padding: 0.75rem; border: 1px solid var(--kit-border); border-radius: 6px;",
                "Span 4 cols"
            }
        }
    }
}

pub fn render_page_header(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            for (lbl, variant) in [
                ("Standard", PageHeaderVariant::Standard),
                ("Compact", PageHeaderVariant::Compact),
                ("Hero", PageHeaderVariant::Hero),
            ] {
                PageHeader {
                    key: "{lbl}",
                    variant,
                    bordered: true,
                    breadcrumbs: vec![HeaderBreadcrumb::new("home", "Home"), HeaderBreadcrumb::new("cur", lbl)],
                    title: format!("{lbl} Header"),
                    badge: Some("v0.1".to_owned()),
                    description: format!("PageHeaderVariant::{lbl} layout demo."),
                    actions: rsx! { button { r#type: "button", "data-slot": "button", "data-variant": "outline", "data-size": "sm", "Action" } },
                }
            }
        }
    }
}

pub fn render_resizable(_s: bool) -> Element {
    rsx! {
        resizable::Group { orientation: Orientation::Horizontal, default_size: 50.0,
            style: "display: flex; min-height: 96px; border: 1px solid var(--kit-border); border-radius: 6px; overflow: hidden;",
            resizable::Panel { primary: true, style: "padding: 0.75rem;", "Primary Panel (50%)" }
            resizable::Handle { aria_label: "Resize panels horizontally" }
            resizable::Panel { style: "padding: 0.75rem;", "Secondary Panel (50%)" }
        }
    }
}

pub fn render_scroll_area(_s: bool) -> Element {
    rsx! {
        scroll_area::Root {
            tabindex: "0",
            direction: ScrollDirection::Vertical,
            scroll_type: ScrollType::Auto,
            style: "max-height: 110px; border: 1px solid var(--kit-border); border-radius: 6px; padding: 0.5rem;",
            for i in 1..=10 {
                div { key: "{i}", style: "padding: 0.25rem 0; font-size: 0.8125rem;", "Scrollable row {i}" }
            }
        }
    }
}

pub fn render_separator(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            div {
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Horizontal (Semantic)" }
                separator::Root { horizontal: true }
            }
            div { style: "display: flex; align-items: center; gap: 0.75rem; height: 24px;",
                span { "Left" }
                separator::Root { horizontal: false, decorative: true, style: "height: 100%;" }
                span { "Right (Decorative Vertical)" }
            }
        }
    }
}

pub fn render_sidebar_frame(_s: bool) -> Element {
    rsx! {
        SidebarFrame {
            aria_label: "Demo sidebar",
            brand: rsx! { strong { "Adoreka" } },
            sections: vec![SidebarNavSection::new(
                "main",
                vec![
                    SidebarNavItem::new("home", "Overview").active(true),
                    SidebarNavItem::new("charts", "Charts").badge("16"),
                    SidebarNavItem::new("soon", "Soon").disabled(true),
                ],
            )
            .label("Workspace")],
            footer: rsx! { span { style: "font-size: 0.75rem; color: var(--kit-fg-muted);", "v0.1.0" } },
        }
    }
}

pub fn render_status_bar(_s: bool) -> Element {
    rsx! {
        status_bar::Root { aria_label: "Editor status bar",
            status_bar::Section { align: StatusSectionAlign::Start,
                status_bar::Item { "main" }
                status_bar::Separator {}
                status_bar::Item { "0 errors" }
            }
            status_bar::Section { align: StatusSectionAlign::Center,
                status_bar::Item { "Rust 2024" }
            }
            status_bar::Section { align: StatusSectionAlign::End,
                status_bar::Item { "UTF-8 · LF" }
            }
        }
    }
}

pub fn render_topbar_frame(_s: bool) -> Element {
    rsx! {
        topbar_frame::TopbarFrame {
            left: rsx! { strong { "Workspace" } },
            search_placeholder: "Search docs…".to_owned(),
            on_open_command_palette: move |()| {},
            on_toggle_sidebar: move |()| {},
            right: rsx! { button { r#type: "button", "data-slot": "button", "data-variant": "outline", "data-size": "sm", "Share" } },
        }
    }
}
