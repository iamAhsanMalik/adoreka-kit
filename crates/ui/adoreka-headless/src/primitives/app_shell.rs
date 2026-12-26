//! Headless application shell layout primitive with optional mobile drawer backdrop.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::data_flag;

/// Semantic application layout frame hosting sidebar, topbar, main content, and mobile nav.
#[component]
pub fn AppShell(
    /// Optional sidebar navigation slot.
    #[props(default)]
    sidebar: Option<Element>,
    /// Optional topbar header slot.
    #[props(default)]
    topbar: Option<Element>,
    /// Optional mobile bottom navigation slot.
    #[props(default)]
    bottom_nav: Option<Element>,
    /// Opens the mobile sidebar overlay when `true`.
    #[props(default = false)]
    mobile_menu_open: bool,
    /// Invoked when the user dismisses the mobile menu overlay.
    #[props(default)]
    on_close_mobile_menu: Option<EventHandler<()>>,
    /// Renders right-to-left document direction when `true`.
    #[props(default = false)]
    rtl: bool,
    /// Disables inner content padding hints when `true`.
    #[props(default = false)]
    full_bleed: bool,
    /// Additional attributes forwarded to the outer shell container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Primary page content rendered inside `<main>`.
    #[props(default)]
    children: Element,
) -> Element {
    rsx! {
        div {
            dir: if rtl { "rtl" } else { "ltr" },
            "data-slot": "app-shell",
            "data-rtl": data_flag(rtl),
            "data-full-bleed": data_flag(full_bleed),
            "data-mobile-menu-open": data_flag(mobile_menu_open),
            ..attributes,
            if let Some(sidebar_node) = sidebar {
                aside {
                    "aria-label": "Sidebar navigation",
                    "data-slot": "app-shell-sidebar",
                    "data-open": data_flag(mobile_menu_open),
                    {sidebar_node}
                }
            }
            if mobile_menu_open {
                div {
                    role: "presentation",
                    "data-slot": "app-shell-backdrop",
                    onclick: move |_| {
                        if let Some(handler) = on_close_mobile_menu {
                            handler.call(());
                        }
                    },
                    onkeydown: move |evt| {
                        if evt.key() == Key::Named(NamedKey::Escape) {
                            evt.prevent_default();
                            if let Some(handler) = on_close_mobile_menu {
                                handler.call(());
                            }
                        }
                    },
                }
            }
            div {
                "data-slot": "app-shell-frame",
                if let Some(topbar_node) = topbar {
                    div { "data-slot": "app-shell-topbar", {topbar_node} }
                }
                main {
                    "data-slot": "app-shell-main",
                    "data-full-bleed": data_flag(full_bleed),
                    {children}
                }
                if let Some(nav_node) = bottom_nav {
                    div { "data-slot": "app-shell-bottom-nav", {nav_node} }
                }
            }
        }
    }
}
