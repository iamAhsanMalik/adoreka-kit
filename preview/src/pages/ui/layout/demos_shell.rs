//! Rich interactive shell/layout demos for `AppShell`, `Resizable`, and `SidebarFrame`.

use adoreka_kit::ui::app_shell;
use adoreka_kit::ui::resizable::{self, Orientation};
use adoreka_kit::ui::sidebar_frame::{SidebarFrame, SidebarNavItem, SidebarNavSection};
use dioxus::prelude::*;

pub fn render_app_shell(_s: bool) -> Element {
    rsx! { AppShellDemo {} }
}

#[component]
fn AppShellDemo() -> Element {
    let mut route = use_signal(|| "Overview");
    let mut sidebar_open = use_signal(|| true);
    let active = *route.read();
    let show_sidebar = *sidebar_open.read();

    rsx! {
        app_shell::AppShell {
            style: "border: 1px solid var(--kit-border); border-radius: 8px; overflow: hidden; min-height: 220px;",
            sidebar: rsx! {
                if show_sidebar {
                    div { style: "display: flex; flex-direction: column; gap: 0.25rem; padding: 0.75rem;",
                        strong { style: "font-size: 0.8125rem; margin-bottom: 0.375rem; color: var(--kit-fg);", "Acme Cloud" }
                        for item in ["Overview", "Analytics", "Settings"] {
                            button {
                                key: "{item}",
                                r#type: "button",
                                "data-slot": "sidebar-frame-link",
                                "data-active": if active == item { "true" } else { "false" },
                                onclick: move |_| route.set(item),
                                "{item}"
                            }
                        }
                    }
                }
            },
            topbar: rsx! {
                div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; padding: 0.5rem 0.75rem; border-bottom: 1px solid var(--kit-border); background: var(--kit-surface);",
                    div { style: "display: flex; align-items: center; gap: 0.5rem;",
                        button {
                            r#type: "button",
                            "data-slot": "button",
                            "data-variant": "outline",
                            "data-size": "xs",
                            onclick: move |_| sidebar_open.set(!show_sidebar),
                            if show_sidebar { "Hide Menu" } else { "Show Menu" }
                        }
                        span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Workspace / {active}" }
                    }
                    span { style: "font-size: 0.6875rem; padding: 0.125rem 0.5rem; border-radius: 999px; background: var(--kit-surface-hover); color: var(--kit-fg-secondary);", "Live" }
                }
            },
            bottom_nav: rsx! {
                div { style: "display: flex; justify-content: space-around; padding: 0.375rem 0.5rem; border-top: 1px solid var(--kit-border); background: var(--kit-surface);",
                    for item in ["Overview", "Analytics", "Settings"] {
                        button {
                            key: "bot-{item}",
                            r#type: "button",
                            style: "min-height: 2rem; border: none; background: transparent; font-size: 0.75rem; font-weight: 600; color: var(--kit-fg); cursor: pointer;",
                            onclick: move |_| route.set(item),
                            "{item}"
                        }
                    }
                }
            },
            div { style: "display: flex; flex-direction: column; gap: 0.5rem; padding: 1rem;",
                strong { style: "font-size: 0.9375rem; color: var(--kit-fg);", "{active} Dashboard" }
                p { style: "margin: 0; font-size: 0.8125rem; color: var(--kit-fg-secondary);",
                    "Responsive AppShell stacks vertically on mobile viewports (< 640px) so main content stays readable."
                }
            }
        }
    }
}

pub fn render_resizable(_s: bool) -> Element {
    rsx! { ResizableDemo {} }
}

#[component]
fn ResizableDemo() -> Element {
    let mut vertical = use_signal(|| false);
    let is_vert = *vertical.read();
    let orientation = if is_vert { Orientation::Vertical } else { Orientation::Horizontal };
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.625rem;",
            div { style: "display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap;",
                button {
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": if is_vert { "outline" } else { "primary" },
                    "data-size": "xs",
                    onclick: move |_| vertical.set(false),
                    "Horizontal"
                }
                button {
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": if is_vert { "primary" } else { "outline" },
                    "data-size": "xs",
                    onclick: move |_| vertical.set(true),
                    "Vertical"
                }
                span { style: "font-size: 0.75rem; color: var(--kit-fg-muted);", "Drag handle or use Arrow keys" }
            }
            resizable::Group {
                orientation,
                default_size: 40.0,
                style: "min-height: 150px;",
                resizable::Panel { primary: true,
                    div { style: "display: flex; flex-direction: column; gap: 0.25rem; font-size: 0.8125rem;",
                        strong { style: "color: var(--kit-fg);", "Explorer" }
                        span { style: "color: var(--kit-fg-secondary); font-family: var(--kit-font-mono); font-size: 0.75rem;", "src/lib.rs" }
                        span { style: "color: var(--kit-fg-secondary); font-family: var(--kit-font-mono); font-size: 0.75rem;", "src/theme.css" }
                        span { style: "color: var(--kit-fg-secondary); font-family: var(--kit-font-mono); font-size: 0.75rem;", "Cargo.toml" }
                    }
                }
                resizable::Handle { aria_label: "Resize panels" }
                resizable::Panel {
                    div { style: "display: flex; flex-direction: column; gap: 0.25rem; font-size: 0.8125rem;",
                        strong { style: "color: var(--kit-fg);", "Editor Preview" }
                        pre { style: "margin: 0; font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-secondary); white-space: pre-wrap;",
                            "pub fn init() {{\n    println!(\"Ready\");\n}}"
                        }
                    }
                }
            }
        }
    }
}

pub fn render_sidebar_frame(_s: bool) -> Element {
    rsx! { SidebarFrameDemo {} }
}

#[component]
fn SidebarFrameDemo() -> Element {
    let mut active = use_signal(|| "home".to_owned());
    let mut collapsed = use_signal(|| false);
    let cur = active.read().clone();
    let is_collapsed = *collapsed.read();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.625rem;",
            div { style: "display: flex; align-items: center; gap: 0.5rem;",
                button {
                    r#type: "button",
                    "data-slot": "button",
                    "data-variant": "outline",
                    "data-size": "xs",
                    onclick: move |_| collapsed.set(!is_collapsed),
                    if is_collapsed { "Expand Sidebar" } else { "Collapse Sidebar" }
                }
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Active: {cur}" }
            }
            div { style: "display: flex; flex-wrap: wrap; border: 1px solid var(--kit-border); border-radius: 8px; overflow: hidden;",
                SidebarFrame {
                    aria_label: "Demo sidebar",
                    collapsed: is_collapsed,
                    brand: rsx! { strong { "Adoreka" } },
                    on_navigate: move |id: String| active.set(id),
                    sections: vec![SidebarNavSection::new(
                        "main",
                        vec![
                            SidebarNavItem::new("home", "Overview").active(cur == "home"),
                            SidebarNavItem::new("charts", "Charts").badge("16").active(cur == "charts"),
                            SidebarNavItem::new("grid", "Data Grid").badge("19").active(cur == "grid"),
                            SidebarNavItem::new("soon", "Legacy").disabled(true),
                        ],
                    )
                    .label("Workspace")],
                    footer: rsx! { span { style: "font-size: 0.75rem; color: var(--kit-fg-muted);", "v0.1.0 · MIT" } },
                }
                div { style: "flex: 1; min-width: 12rem; padding: 1rem; background: var(--kit-surface-subtle); font-size: 0.8125rem; color: var(--kit-fg-secondary);",
                    "Showing workspace panel for ",
                    strong { style: "color: var(--kit-fg);", "{cur}" },
                    "."
                }
            }
        }
    }
}
