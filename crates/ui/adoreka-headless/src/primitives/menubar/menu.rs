//! Menubar [`Menu`], [`Trigger`], [`Popup`], and [`Item`] parts.

use std::cell::Cell;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::MenubarCtx;
use crate::core::{
    RovingState, aria_bool, data_flag, use_animated_open, use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
pub(super) struct MenuCtx {
    pub(super) index: Signal<usize>,
    pub(super) popup_id: Signal<String>,
    pub(super) item_roving: RovingState,
    pub(super) pending_focus_first: Signal<bool>,
    pub(super) pending_focus_last: Signal<bool>,
}

#[derive(Clone, Copy)]
pub(super) struct MenuPopupCtx {
    pub(super) next_item_idx: CopyValue<Cell<usize>>,
}

/// Props for [`Menu`].
#[derive(Props, Clone, PartialEq)]
pub struct MenuProps {
    /// Zero-based position inside [`super::Root`].
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Single top-level menu slot inside a [`super::Root`] menubar.
#[component]
pub fn Menu(props: MenuProps) -> Element {
    let bar = use_context::<MenubarCtx>();
    let index_prop = props.index;
    let mut index = use_signal(|| index_prop);
    use_effect(use_reactive!(|(index_prop,)| {
        if *index.peek() != index_prop {
            index.set(index_prop);
        }
    }));
    let popup_id = use_unique_id();
    let item_roving = use_roving_state(0);
    let pending_focus_first = use_signal(|| false);
    let pending_focus_last = use_signal(|| false);
    use_context_provider(|| MenuCtx {
        index,
        popup_id,
        item_roving,
        pending_focus_first,
        pending_focus_last,
    });

    let is_open = *bar.active_menu.read() == Some(*index.read());
    rsx! {
        div {
            "data-slot": "menubar-menu",
            "data-state": if is_open { "open" } else { "closed" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables this menu trigger.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Menubar trigger (`role="menuitem"`, `aria-haspopup="menu"`, `aria-expanded`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut bar = use_context::<MenubarCtx>();
    let mut menu = use_context::<MenuCtx>();
    let idx = *menu.index.read();
    let is_open = *bar.active_menu.read() == Some(idx);
    let is_disabled = (props.disabled)();
    let trigger_id = bar.roving.item_id(idx);
    bar.roving.register(idx, trigger_id.clone(), is_disabled);
    let tab_index = if bar.roving.is_tab_stop(idx) { 0 } else { -1 };
    let pid = menu.popup_id.read().clone();

    rsx! {
        button {
            id: "{trigger_id}",
            r#type: "button",
            role: "menuitem",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid),
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "menubar-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onmounted: move |evt| bar.roving.register_mounted(*menu.index.peek(), evt.data()),
            onfocus: move |_| bar.roving.set_focused(*menu.index.peek()),
            onmouseenter: move |_| {
                let cur_idx = *menu.index.peek();
                let cur = *bar.active_menu.peek();
                if cur.is_some() && cur != Some(cur_idx) && !(props.disabled)() {
                    bar.active_menu.set(Some(cur_idx));
                }
            },
            onclick: move |_| {
                if !(props.disabled)() {
                    let cur_idx = *menu.index.peek();
                    let cur = *bar.active_menu.peek();
                    let next = if cur == Some(cur_idx) { None } else { Some(cur_idx) };
                    if cur != next {
                        bar.active_menu.set(next);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let cur_idx = *menu.index.peek();
                let target = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) => bar.roving.focus_move(cur_idx, 1, true),
                    Key::Named(NamedKey::ArrowLeft) => bar.roving.focus_move(cur_idx, -1, true),
                    Key::Named(NamedKey::Home) => bar.roving.focus_first(),
                    Key::Named(NamedKey::End) => bar.roving.focus_last(),
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        menu.pending_focus_last.set(false);
                        menu.pending_focus_first.set(true);
                        if *bar.active_menu.peek() != Some(cur_idx) {
                            bar.active_menu.set(Some(cur_idx));
                        } else if menu.item_roving.has_enabled_item() {
                            menu.pending_focus_first.set(false);
                            menu.item_roving.focus_first();
                        }
                        return;
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        menu.pending_focus_first.set(false);
                        menu.pending_focus_last.set(true);
                        if *bar.active_menu.peek() != Some(cur_idx) {
                            bar.active_menu.set(Some(cur_idx));
                        } else if menu.item_roving.has_enabled_item() {
                            menu.pending_focus_last.set(false);
                            menu.item_roving.focus_last();
                        }
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                let cur = *bar.active_menu.peek();
                if cur.is_some() && cur != Some(target) {
                    bar.active_menu.set(Some(target));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Item`] entries.
    pub children: Element,
}

#[component]
pub(super) fn PopupScope(children: Element) -> Element {
    let next_item_idx = use_hook(|| CopyValue::new(Cell::new(0usize)));
    use_context_provider(|| MenuPopupCtx { next_item_idx });
    rsx! { {children} }
}

/// Popup menu list revealed under the active [`Menu`].
#[component]
pub fn Popup(props: PopupProps) -> Element {
    #[cfg(not(target_arch = "wasm32"))]
    let mut bar = use_context::<MenubarCtx>();
    #[cfg(target_arch = "wasm32")]
    let bar = use_context::<MenubarCtx>();
    let mut menu = use_context::<MenuCtx>();
    let is_open_memo = use_memo(move || *bar.active_menu.read() == Some(*menu.index.read()));
    let anim = use_animated_open(is_open_memo);
    use_effect(move || {
        if !is_open_memo() {
            if *menu.pending_focus_first.peek() {
                menu.pending_focus_first.set(false);
            }
            if *menu.pending_focus_last.peek() {
                menu.pending_focus_last.set(false);
            }
            return;
        }
        let want_first = *menu.pending_focus_first.read();
        let want_last = *menu.pending_focus_last.read();
        if (want_first || want_last) && menu.item_roving.has_enabled_item() {
            if want_first {
                menu.pending_focus_first.set(false);
                menu.item_roving.focus_first();
            } else {
                menu.pending_focus_last.set(false);
                menu.item_roving.focus_last();
            }
        }
    });
    if !anim.render() {
        return rsx! {};
    }
    let is_open = is_open_memo();
    let pid = menu.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "menu",
            "data-slot": "menubar-popup",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            onmounted: move |evt| anim.onmounted(evt.data()),
            onkeydown: move |evt: KeyboardEvent| {
                #[cfg(not(target_arch = "wasm32"))]
                if matches!(evt.key(), Key::Named(NamedKey::Escape)) {
                    evt.prevent_default();
                    evt.stop_propagation();
                    let cur_idx = *menu.index.peek();
                    if bar.active_menu.peek().is_some() {
                        bar.active_menu.set(None);
                    }
                    bar.roving.focus_index(cur_idx);
                }
                #[cfg(target_arch = "wasm32")]
                let _ = (evt, bar, menu);
            },
            ..props.attributes,
            PopupScope { {props.children} }
        }
    }
}
