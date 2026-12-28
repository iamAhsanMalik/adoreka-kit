//! Accessible navigation menu bar primitives (`<nav>`, expandable submenus).

mod item;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, dom, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

pub use item::{Item, ItemProps, Popup, PopupProps};

const HOVER_OPEN_DELAY_MS: u32 = 120;
const HOVER_CLOSE_DELAY_MS: u32 = 150;

#[derive(Clone, Copy)]
pub(crate) struct NavbarCtx {
    pub active_nav: Signal<Option<usize>>,
    pub roving: RovingState,
    pub hover_open: CopyValue<Option<dom::TimeoutGuard>>,
    pub hover_close: CopyValue<Option<dom::TimeoutGuard>>,
}

impl NavbarCtx {
    pub fn cancel_open(&mut self) {
        if let Ok(mut slot) = self.hover_open.try_write() {
            slot.take();
        }
    }

    pub fn cancel_close(&mut self) {
        if let Ok(mut slot) = self.hover_close.try_write() {
            slot.take();
        }
    }

    pub fn cancel_timers(&mut self) {
        self.cancel_open();
        self.cancel_close();
    }

    pub fn schedule_open(&mut self, index: usize) {
        self.cancel_timers();
        let mut active_nav = self.active_nav;
        let guard = dom::schedule_timeout(HOVER_OPEN_DELAY_MS, move || {
            if let Ok(mut active) = active_nav.try_write() {
                *active = Some(index);
            }
        });
        if let Ok(mut slot) = self.hover_open.try_write() {
            *slot = guard;
        }
    }

    pub fn schedule_close(&mut self, index: usize) {
        self.cancel_open();
        let mut active_nav = self.active_nav;
        let guard = dom::schedule_timeout(HOVER_CLOSE_DELAY_MS, move || {
            if let Ok(mut active) = active_nav.try_write()
                && *active == Some(index)
            {
                *active = None;
            }
        });
        if let Ok(mut slot) = self.hover_close.try_write() {
            *slot = guard;
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct NavCtx {
    pub index: Signal<usize>,
    pub popup_id: Signal<String>,
    pub item_roving: RovingState,
    pub pending_focus_first: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible navigation landmark label.
    #[props(default = "Main navigation".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Nav`] sections or links.
    pub children: Element,
}

/// Top-level navigation bar landmark (`<nav>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let mut active_nav = use_signal(|| None::<usize>);
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let roving = use_roving_state(0);
    let mut hover_open = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
    let mut hover_close = use_hook(|| CopyValue::new(None::<dom::TimeoutGuard>));
    let has_active = use_memo(move || active_nav.read().is_some());
    let mut bar_ctx = NavbarCtx { active_nav, roving, hover_open, hover_close };
    use_context_provider(|| bar_ctx);
    use_drop(move || {
        if let Ok(mut slot) = hover_open.try_write() {
            slot.take();
        }
        if let Ok(mut slot) = hover_close.try_write() {
            slot.take();
        }
    });
    use_outside_dismiss_when(root_id, has_active, move || {
        bar_ctx.cancel_timers();
        if active_nav.peek().is_some() {
            active_nav.set(None);
        }
    });
    use_escape_layer(has_active, move || {
        bar_ctx.cancel_timers();
        let cur = *active_nav.peek();
        if let Some(idx) = cur {
            active_nav.set(None);
            roving.focus_index(idx);
        }
    });

    let rid = root_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);
    rsx! {
        nav {
            aria_label: "{props.aria_label}",
            "data-slot": "navbar",
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Nav`].
#[derive(Props, Clone, PartialEq)]
pub struct NavProps {
    /// Zero-based index identifying this expandable navigation section.
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Expandable navigation group inside [`Root`].
#[component]
pub fn Nav(props: NavProps) -> Element {
    let mut bar = use_context::<NavbarCtx>();
    let mut index_sig = use_signal(|| props.index);
    let incoming_index = props.index;
    use_effect(use_reactive!(|(incoming_index,)| {
        if *index_sig.peek() != incoming_index {
            index_sig.set(incoming_index);
        }
    }));
    let popup_id = use_unique_id();
    let item_roving = use_roving_state(0);
    let pending_focus_first = use_signal(|| false);
    use_context_provider(|| NavCtx {
        index: index_sig,
        popup_id,
        item_roving,
        pending_focus_first,
    });
    let idx = *index_sig.read();
    let is_open = *bar.active_nav.read() == Some(idx);
    rsx! {
        div {
            "data-slot": "navbar-nav",
            "data-state": if is_open { "open" } else { "closed" },
            onmouseenter: move |_| bar.cancel_close(),
            onmouseleave: move |_| {
                let cur_idx = *index_sig.peek();
                if *bar.active_nav.peek() == Some(cur_idx) {
                    bar.schedule_close(cur_idx);
                } else {
                    bar.cancel_open();
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

fn handle_trigger_keydown(
    mut bar: NavbarCtx,
    mut nav: NavCtx,
    idx: usize,
    disabled: bool,
    evt: &KeyboardEvent,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowRight) => {
            evt.prevent_default();
            bar.cancel_timers();
            let next = bar.roving.focus_move(idx, 1, true);
            if bar.active_nav.peek().is_some() {
                bar.active_nav.set(Some(next));
            }
        }
        Key::Named(NamedKey::ArrowLeft) => {
            evt.prevent_default();
            bar.cancel_timers();
            let next = bar.roving.focus_move(idx, -1, true);
            if bar.active_nav.peek().is_some() {
                bar.active_nav.set(Some(next));
            }
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            bar.cancel_timers();
            let next = bar.roving.focus_first();
            if bar.active_nav.peek().is_some() {
                bar.active_nav.set(Some(next));
            }
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            bar.cancel_timers();
            let next = bar.roving.focus_last();
            if bar.active_nav.peek().is_some() {
                bar.active_nav.set(Some(next));
            }
        }
        Key::Named(NamedKey::ArrowDown) if !disabled => {
            evt.prevent_default();
            bar.cancel_timers();
            nav.pending_focus_first.set(true);
            if *bar.active_nav.peek() != Some(idx) {
                bar.active_nav.set(Some(idx));
            } else if nav.item_roving.has_enabled_item() {
                nav.pending_focus_first.set(false);
                nav.item_roving.focus_first();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        Key::Named(NamedKey::Escape) if bar.active_nav.peek().is_some() => {
            evt.prevent_default();
            bar.cancel_timers();
            bar.active_nav.set(None);
        }
        _ => {}
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Disables toggling this nav group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the sibling [`Popup`] panel (`aria-expanded`, `aria-controls`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut bar = use_context::<NavbarCtx>();
    let nav = use_context::<NavCtx>();
    let idx = *nav.index.read();
    let is_disabled = (props.disabled)();
    let trigger_id = bar.roving.item_id(idx);
    bar.roving.register(idx, trigger_id.clone(), is_disabled);
    let is_open = *bar.active_nav.read() == Some(idx);
    let tab_index = if bar.roving.is_tab_stop(idx) { "0" } else { "-1" };
    let pid = nav.popup_id.read().clone();

    rsx! {
        button {
            id: "{trigger_id}",
            r#type: "button",
            tabindex: tab_index,
            aria_expanded: aria_bool(is_open),
            aria_controls: is_open.then_some(pid),
            disabled: is_disabled,
            "data-slot": "navbar-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| bar.roving.register_mounted(*nav.index.peek(), evt.data()),
            onfocus: move |_| bar.roving.set_focused(*nav.index.peek()),
            onmouseenter: move |_| {
                bar.cancel_close();
                if !(props.disabled)() {
                    let target = *nav.index.peek();
                    let cur = *bar.active_nav.peek();
                    if cur.is_some() && cur != Some(target) {
                        bar.active_nav.set(Some(target));
                    } else if cur.is_none() {
                        bar.schedule_open(target);
                    }
                }
            },
            onclick: move |_| {
                bar.cancel_timers();
                if !(props.disabled)() {
                    let target = *nav.index.peek();
                    let cur = *bar.active_nav.peek();
                    let next = if cur == Some(target) { None } else { Some(target) };
                    if cur != next {
                        bar.active_nav.set(next);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                handle_trigger_keydown(bar, nav, *nav.index.peek(), (props.disabled)(), &evt);
            },
            ..props.attributes,
            {props.children}
        }
    }
}
