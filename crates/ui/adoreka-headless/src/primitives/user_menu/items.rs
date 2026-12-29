//! Internal menu item rendering and keyboard helpers for [`super::UserMenu`].

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, dom};

use super::UserMenuItem;

#[derive(Clone, Copy)]
pub(super) struct MenuCloseCtx {
    pub(super) open: Signal<bool>,
    pub(super) trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) trigger_id: Signal<String>,
}

impl MenuCloseCtx {
    pub(super) fn close_and_restore(mut self) {
        self.open.set(false);
        let mounted = self.trigger_mounted.try_peek().ok().and_then(|g| g.clone());
        let tid = self.trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
        dom::focus_mounted(mounted, &tid);
    }
}

pub(super) fn handle_trigger_key(
    evt: &KeyboardEvent,
    mut open: Signal<bool>,
    mut pending: Signal<Option<bool>>,
    roving: RovingState,
) {
    let first = match evt.key() {
        Key::Named(NamedKey::ArrowDown) => true,
        Key::Named(NamedKey::ArrowUp) => false,
        _ => return,
    };
    evt.prevent_default();
    if *open.peek() {
        if first {
            roving.focus_first();
        } else {
            roving.focus_last();
        }
    } else {
        pending.set(Some(first));
        open.set(true);
    }
}

pub(super) fn render_menu_item(
    idx: usize,
    item: UserMenuItem,
    close: MenuCloseCtx,
    roving: RovingState,
    on_action: Option<EventHandler<String>>,
) -> Element {
    let item_id = item.id.clone();
    let dom_id = roving.item_id(idx);
    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
    rsx! {
        button {
            key: "{item_id}",
            id: "{dom_id}",
            r#type: "button",
            role: "menuitem",
            tabindex: "{tab_index}",
            "data-slot": "user-menu-item",
            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
            onfocus: move |_| roving.set_focused(idx),
            onkeydown: move |evt| handle_menu_key(&evt, idx, roving, close),
            onclick: move |_| {
                close.close_and_restore();
                if let Some(handler) = on_action { handler.call(item_id.clone()); }
            },
            if let Some(icon) = item.icon {
                span { aria_hidden: "true", {icon} }
            }
            span { {item.label} }
            if let Some(badge) = item.badge {
                span { "data-slot": "user-menu-badge", {badge} }
            }
        }
    }
}

pub(super) fn render_sign_out(
    idx: usize,
    with_separator: bool,
    close: MenuCloseCtx,
    roving: RovingState,
    handler: EventHandler<()>,
) -> Element {
    let dom_id = roving.item_id(idx);
    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
    rsx! {
        if with_separator {
            div { role: "separator", aria_orientation: "horizontal" }
        }
        button {
            id: "{dom_id}",
            r#type: "button",
            role: "menuitem",
            tabindex: "{tab_index}",
            "data-slot": "user-menu-sign-out",
            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
            onfocus: move |_| roving.set_focused(idx),
            onkeydown: move |evt| handle_menu_key(&evt, idx, roving, close),
            onclick: move |_| { close.close_and_restore(); handler.call(()); },
            "Sign out"
        }
    }
}

fn handle_menu_key(evt: &KeyboardEvent, idx: usize, roving: RovingState, mut close: MenuCloseCtx) {
    let Key::Named(key) = evt.key() else { return };
    if matches!(key, NamedKey::ArrowDown | NamedKey::ArrowUp | NamedKey::Home | NamedKey::End) {
        evt.prevent_default();
    }
    match key {
        NamedKey::ArrowDown => {
            let _ = roving.focus_move(idx, 1, true);
        }
        NamedKey::ArrowUp => {
            let _ = roving.focus_move(idx, -1, true);
        }
        NamedKey::Home => {
            let _ = roving.focus_first();
        }
        NamedKey::End => {
            let _ = roving.focus_last();
        }
        #[cfg(not(target_arch = "wasm32"))]
        NamedKey::Escape => {
            evt.prevent_default();
            close.close_and_restore();
        }
        NamedKey::Tab => close.open.set(false),
        _ => {}
    }
}
