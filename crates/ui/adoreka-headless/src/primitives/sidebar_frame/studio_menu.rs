//! Studio option data model and switcher menu rendering for `StudioContextHeader`.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, aria_bool, data_flag, dom};

/// Single studio entry rendered inside [`super::StudioContextHeader`]'s switcher menu.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioOption {
    /// Stable studio identifier passed to `on_select_studio`.
    pub id: String,
    /// Primary visible studio label.
    pub label: String,
    /// Optional trailing badge text (for example `"New"` or a count).
    pub badge: Option<String>,
    /// Optional decorative leading icon element.
    pub icon: Option<Element>,
}

impl StudioOption {
    /// Creates a new studio option.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), badge: None, icon: None }
    }

    /// Sets the optional trailing badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Attaches a decorative leading icon element.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }
}

#[derive(Clone, Copy)]
pub(super) struct StudioCloseCtx {
    pub(super) open: Signal<bool>,
    pub(super) trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub(super) trigger_id: Signal<String>,
}

impl StudioCloseCtx {
    pub(super) fn close_and_restore(mut self) {
        self.open.set(false);
        let mounted = self.trigger_mounted.try_peek().ok().and_then(|g| g.clone());
        let tid = self.trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
        dom::focus_mounted(mounted, &tid);
    }
}

pub(super) fn render_studio_option(
    idx: usize,
    opt: StudioOption,
    active_id: &str,
    close: StudioCloseCtx,
    roving: RovingState,
    on_select: Option<EventHandler<String>>,
) -> Element {
    let selected = opt.id == active_id;
    let opt_id = opt.id.clone();
    let dom_id = roving.item_id(idx);
    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
    rsx! {
        button {
            key: "{opt_id}",
            id: "{dom_id}",
            r#type: "button",
            role: "menuitemradio",
            aria_checked: aria_bool(selected),
            tabindex: "{tab_index}",
            "data-slot": "studio-context-option",
            "data-active": data_flag(selected),
            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
            onfocus: move |_| roving.set_focused(idx),
            onkeydown: move |evt| handle_menu_key(&evt, idx, roving, close),
            onclick: move |_| {
                close.close_and_restore();
                if let Some(handler) = on_select {
                    handler.call(opt_id.clone());
                }
            },
            if let Some(ic) = opt.icon {
                span { "data-slot": "studio-context-option-icon", aria_hidden: "true", {ic} }
            }
            span { "data-slot": "studio-context-option-label", {opt.label} }
            if let Some(badge) = opt.badge {
                span { "data-slot": "studio-context-option-badge", {badge} }
            }
        }
    }
}

fn handle_menu_key(evt: &KeyboardEvent, idx: usize, roving: RovingState, close: StudioCloseCtx) {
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
        _ => {
            #[cfg(target_arch = "wasm32")]
            let _ = close;
        }
    }
}
