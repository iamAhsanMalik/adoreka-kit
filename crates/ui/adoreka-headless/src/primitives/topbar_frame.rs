//! Headless topbar banner frame primitive.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag};
use crate::primitives::app_shell::AppShellCtx;

/// Props for [`TopbarFrame`].
#[derive(Props, Clone, PartialEq)]
pub struct TopbarFrameProps {
    /// Optional workspace/scope switcher slot.
    #[props(default)]
    pub switcher: Option<Element>,
    /// Optional left-side slot.
    #[props(default)]
    pub left: Option<Element>,
    /// Optional centered slot.
    #[props(default)]
    pub center: Option<Element>,
    /// Optional right-aligned actions slot.
    #[props(default)]
    pub right: Option<Element>,
    /// Current collapsed state of the sidebar toggle button.
    #[props(default = false)]
    pub sidebar_collapsed: bool,
    /// Called when the sidebar toggle button is clicked.
    #[props(default)]
    pub on_toggle_sidebar: Option<EventHandler<()>>,
    /// Called when the command-palette search trigger is clicked.
    #[props(default)]
    pub on_open_command_palette: Option<EventHandler<()>>,
    /// Label inside the command-palette trigger button.
    #[props(default = "Search or jump to...".to_owned())]
    pub search_placeholder: String,
    /// Keyboard shortcut hint rendered inside the search trigger.
    #[props(default = "⌘K".to_owned())]
    pub search_shortcut: String,
    /// Renders a mobile drawer toggle button when `true`.
    #[props(default = false)]
    pub show_mobile_menu_button: bool,
    /// Hides the search trigger on compact mobile layouts via `data-hide-mobile-search`.
    #[props(default = false)]
    pub hide_mobile_search: bool,
    /// Optional mobile brand slot.
    #[props(default)]
    pub mobile_brand: Option<Element>,
    /// Optional mobile header title.
    #[props(default)]
    pub mobile_title: Option<String>,
    /// Called when the mobile menu button is clicked.
    #[props(default)]
    pub on_open_mobile_menu: Option<EventHandler<()>>,
    /// Called when the mobile back button is clicked.
    #[props(default)]
    pub on_mobile_back: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the `<header>` landmark.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Semantic application header banner with sidebar, search, and mobile controls.
#[component]
pub fn TopbarFrame(props: TopbarFrameProps) -> Element {
    let shell_ctx = try_use_context::<AppShellCtx>();
    let mobile_open = shell_ctx.is_some_and(|s| *s.mobile_menu_open.read());
    let mobile_controls = shell_ctx
        .and_then(|s| (*s.has_sidebar.read()).then_some(s.sidebar_id).flatten())
        .map(|id| id.read().clone());

    rsx! {
        header {
            role: "banner",
            "data-slot": "topbar-frame",
            "data-sidebar-collapsed": data_flag(props.sidebar_collapsed),
            "data-hide-mobile-search": data_flag(props.hide_mobile_search),
            ..props.attributes,
            div {
                "data-slot": "topbar-frame-left",
                if props.show_mobile_menu_button {
                    button {
                        r#type: "button",
                        aria_expanded: shell_ctx.map(|_| aria_bool(mobile_open)),
                        aria_controls: mobile_controls,
                        "aria-label": "Navigation menu",
                        "data-slot": "topbar-frame-mobile-menu",
                        onclick: move |_| {
                            if let Some(handler) = props.on_open_mobile_menu {
                                handler.call(());
                            } else if let Some(shell) = shell_ctx {
                                if *shell.mobile_menu_open.peek() {
                                    shell.request_close_mobile_menu.call(());
                                } else {
                                    shell.request_open_mobile_menu.call(());
                                }
                            }
                        },
                        "Menu"
                    }
                }
                if let Some(on_back) = props.on_mobile_back {
                    button {
                        r#type: "button",
                        "aria-label": "Go back",
                        "data-slot": "topbar-frame-mobile-back",
                        onclick: move |_| on_back.call(()),
                        "Back"
                    }
                }
                if let Some(on_toggle) = props.on_toggle_sidebar {
                    button {
                        r#type: "button",
                        aria_expanded: aria_bool(!props.sidebar_collapsed),
                        "aria-label": "Toggle sidebar",
                        "data-slot": "topbar-frame-sidebar-toggle",
                        onclick: move |_| on_toggle.call(()),
                        "Sidebar"
                    }
                }
                if let Some(brand) = props.mobile_brand {
                    div { "data-slot": "topbar-frame-mobile-brand", {brand} }
                }
                if let Some(title) = props.mobile_title {
                    span { "data-slot": "topbar-frame-mobile-title", {title} }
                }
                if let Some(switcher) = props.switcher {
                    div { "data-slot": "topbar-frame-switcher", {switcher} }
                }
                if let Some(left) = props.left {
                    div { "data-slot": "topbar-frame-left-slot", {left} }
                }
            }
            div {
                "data-slot": "topbar-frame-center",
                if let Some(center) = props.center {
                    {center}
                } else if let Some(on_open) = props.on_open_command_palette {
                    button {
                        r#type: "button",
                        "data-slot": "topbar-frame-search",
                        onclick: move |_| on_open.call(()),
                        span { "data-slot": "topbar-frame-search-label", {props.search_placeholder.clone()} }
                        kbd { "data-slot": "topbar-frame-shortcut", {props.search_shortcut} }
                    }
                }
            }
            if let Some(right) = props.right {
                div { "data-slot": "topbar-frame-right", {right} }
            }
        }
    }
}
