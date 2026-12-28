//! Headless application shell layout primitive with optional mobile drawer backdrop.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, use_escape_layer, use_focus_trap, use_unique_id};

/// Shared context connecting [`AppShell`] drawer state with nested [`super::topbar_frame::TopbarFrame`].
#[derive(Clone, Copy)]
pub(crate) struct AppShellCtx {
    pub(crate) mobile_menu_open: Signal<bool>,
    pub(crate) request_open_mobile_menu: Callback<()>,
    pub(crate) request_close_mobile_menu: Callback<()>,
    pub(crate) sidebar_id: Signal<String>,
}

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
    /// Invoked when the user opens the mobile menu overlay via shared context.
    #[props(default)]
    on_open_mobile_menu: Option<EventHandler<()>>,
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
    let sidebar_id = use_unique_id();
    let mut open_sig = use_signal(|| mobile_menu_open);
    use_effect(use_reactive!(|(mobile_menu_open,)| {
        if *open_sig.peek() != mobile_menu_open {
            open_sig.set(mobile_menu_open);
        }
    }));

    let mut on_open_sig = use_signal(|| on_open_mobile_menu);
    let mut on_close_sig = use_signal(|| on_close_mobile_menu);
    use_effect(use_reactive!(|(on_open_mobile_menu,)| {
        on_open_sig.set(on_open_mobile_menu);
    }));
    use_effect(use_reactive!(|(on_close_mobile_menu,)| {
        on_close_sig.set(on_close_mobile_menu);
    }));

    let request_open = use_callback(move |()| {
        if let Some(handler) = *on_open_sig.peek() {
            handler.call(());
        } else {
            open_sig.set(true);
        }
    });
    let request_close = use_callback(move |()| {
        if let Some(handler) = *on_close_sig.peek() {
            handler.call(());
        } else {
            open_sig.set(false);
        }
    });

    use_escape_layer(open_sig, move || request_close.call(()));
    use_focus_trap(sidebar_id, open_sig);

    use_context_provider(|| AppShellCtx {
        mobile_menu_open: open_sig,
        request_open_mobile_menu: request_open,
        request_close_mobile_menu: request_close,
        sidebar_id,
    });

    let is_open = *open_sig.read();

    rsx! {
        div {
            dir: if rtl { "rtl" } else { "ltr" },
            "data-slot": "app-shell",
            "data-rtl": data_flag(rtl),
            "data-full-bleed": data_flag(full_bleed),
            "data-mobile-menu-open": data_flag(is_open),
            ..attributes,
            if let Some(sidebar_node) = sidebar {
                aside {
                    id: "{sidebar_id}",
                    role: is_open.then_some("dialog"),
                    aria_modal: is_open.then_some("true"),
                    "aria-label": "Sidebar navigation",
                    "data-slot": "app-shell-sidebar",
                    "data-open": data_flag(is_open),
                    onkeydown: move |evt| {
                        if evt.key() == Key::Named(NamedKey::Escape) && *open_sig.peek() {
                            evt.prevent_default();
                            request_close.call(());
                        }
                    },
                    {sidebar_node}
                }
            }
            if is_open {
                div {
                    role: "presentation",
                    "data-slot": "app-shell-backdrop",
                    onclick: move |_| request_close.call(()),
                    onkeydown: move |evt| {
                        if evt.key() == Key::Named(NamedKey::Escape) {
                            evt.prevent_default();
                            request_close.call(());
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
