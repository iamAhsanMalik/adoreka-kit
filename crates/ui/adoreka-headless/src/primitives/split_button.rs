//! Headless split-button primitive with primary action and menu popup.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    ContentAlign, RovingState, aria_bool, data_flag, dom, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

/// Single secondary action rendered inside a [`SplitButton`] menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitButtonItem {
    /// Stable identifier passed to `on_select`.
    pub id: String,
    /// Visible menuitem label.
    pub label: String,
    /// Disables the menuitem when `true`.
    pub disabled: bool,
}

impl SplitButtonItem {
    /// Creates an enabled split-button menu item.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), disabled: false }
    }

    /// Marks the menu item as disabled.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn close_and_restore(
    mut open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
) {
    open.set(false);
    let mounted = trigger_mounted.try_peek().ok().and_then(|g| g.clone());
    let tid = trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
    dom::focus_mounted(mounted, &tid);
}

fn handle_menu_item_keydown(
    idx: usize,
    evt: &KeyboardEvent,
    roving: RovingState,
    mut open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            roving.focus_move(idx, 1, true);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            roving.focus_move(idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            roving.focus_last();
        }
        #[cfg(not(target_arch = "wasm32"))]
        Key::Named(NamedKey::Escape) => {
            evt.prevent_default();
            close_and_restore(open, trigger_mounted, trigger_id);
        }
        Key::Named(NamedKey::Tab) => open.set(false),
        _ => {
            #[cfg(target_arch = "wasm32")]
            let _ = (open, trigger_mounted, trigger_id);
        }
    }
}

fn render_split_menu(
    menu_id: &str,
    menu_aria_label: &str,
    align_attr: &'static str,
    items: Vec<SplitButtonItem>,
    roving: RovingState,
    open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
    on_select: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        div {
            id: menu_id.to_owned(),
            role: "menu",
            "aria-label": menu_aria_label.to_owned(),
            "data-slot": "split-button-menu",
            "data-align": align_attr,
            for (idx, item) in items.into_iter().enumerate() {
                {
                    let item_id = item.id.clone();
                    let item_dom_id = format!("{menu_id}-item-{idx}");
                    let item_disabled = item.disabled;
                    let tab_index = if roving.is_tab_stop(idx) { "0" } else { "-1" };
                    rsx! {
                        button {
                            key: "{item_id}",
                            id: item_dom_id,
                            r#type: "button",
                            role: "menuitem",
                            disabled: item_disabled,
                            tabindex: tab_index,
                            "data-slot": "split-button-item",
                            onmounted: move |evt| roving.register_mounted(idx, evt.data()),
                            onfocus: move |_| roving.set_focused(idx),
                            onclick: move |_| {
                                if !item_disabled {
                                    close_and_restore(open, trigger_mounted, trigger_id);
                                    if let Some(handler) = on_select {
                                        handler.call(item_id.clone());
                                    }
                                }
                            },
                            onkeydown: move |evt: KeyboardEvent| {
                                handle_menu_item_keydown(idx, &evt, roving, open, trigger_mounted, trigger_id);
                            },
                            {item.label}
                        }
                    }
                }
            }
        }
    }
}

/// Primary action button paired with a keyboard-accessible dropdown menu trigger.
#[component]
pub fn SplitButton(
    /// Visible label for the primary action button.
    label: String,
    /// Secondary menu items rendered when the menu trigger is expanded.
    #[props(default)]
    items: Vec<SplitButtonItem>,
    /// Horizontal alignment of the popup relative to the group.
    #[props(default)]
    align: ContentAlign,
    /// Disables both buttons when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Accessible label for the menu toggle button.
    #[props(default = "More options".to_owned())]
    menu_aria_label: String,
    /// Optional leading icon slot inside the primary button.
    #[props(default)]
    left_icon: Option<Element>,
    /// Called when the primary button is activated.
    #[props(default)]
    on_click: Option<EventHandler<()>>,
    /// Called with the selected item's `id` when a menuitem is activated.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer group container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut open = use_signal(|| false);
    let mut pending_focus = use_signal(|| None::<bool>);
    let mut disabled_sig = use_signal(|| disabled);
    use_effect(use_reactive!(|(disabled,)| {
        if *disabled_sig.peek() != disabled {
            disabled_sig.set(disabled);
        }
        if disabled && *open.peek() {
            open.set(false);
        }
    }));
    let is_open = use_memo(move || open() && !disabled_sig());
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &attributes);
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let menu_id = use_unique_id()();
    let roving = use_roving_state(0);
    let entries: Vec<(String, bool)> = items
        .iter()
        .enumerate()
        .map(|(i, it)| (format!("{menu_id}-item-{i}"), it.disabled))
        .collect();
    roving.sync_items(entries);
    use_effect(move || {
        let open_now = is_open();
        let pending = *pending_focus.read();
        if !open_now {
            if pending.is_some() {
                pending_focus.set(None);
            }
            return;
        }
        if let Some(first) = pending
            && roving.has_enabled_item()
        {
            pending_focus.set(None);
            if first {
                roving.focus_first();
            } else {
                roving.focus_last();
            }
        }
    });
    use_escape_layer(is_open, move || close_and_restore(open, trigger_mounted, trigger_id));
    use_outside_dismiss_when(root_id, is_open, move || open.set(false));

    let align_attr = align.as_str();
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", root_id.read().clone(), None, false)],
        attributes,
    ]);

    let controls_id = is_open().then_some(menu_id.clone());

    rsx! {
        div {
            role: "group",
            "data-slot": "split-button",
            "data-open": data_flag(is_open()),
            "data-align": align_attr,
            "data-disabled": data_flag(disabled),
            ..merged,
            button {
                r#type: "button", disabled, "data-slot": "split-button-primary",
                onclick: move |_| if !disabled && let Some(handler) = on_click { handler.call(()); },
                if let Some(icon) = left_icon {
                    span { "data-slot": "split-button-icon", aria_hidden: "true", {icon} }
                }
                {label}
            }
            button {
                id: trigger_id.read().clone(), r#type: "button", disabled,
                "data-slot": "split-button-trigger",
                "aria-label": menu_aria_label.clone(), aria_haspopup: "menu",
                aria_expanded: aria_bool(is_open()),
                aria_controls: controls_id,
                onmounted: move |evt| { let mut tm = trigger_mounted; tm.set(Some(evt.data())); },
                onclick: move |_| if !disabled { let next = !*open.peek(); open.set(next); },
                onkeydown: move |evt: KeyboardEvent| {
                    if disabled { return; }
                    match evt.key() {
                        Key::Named(NamedKey::ArrowDown) => {
                            evt.prevent_default();
                            if is_open() { roving.focus_first(); } else { pending_focus.set(Some(true)); open.set(true); }
                        }
                        Key::Named(NamedKey::ArrowUp) => {
                            evt.prevent_default();
                            if is_open() { roving.focus_last(); } else { pending_focus.set(Some(false)); open.set(true); }
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        Key::Named(NamedKey::Escape) if is_open() => { evt.prevent_default(); open.set(false); }
                        _ => {}
                    }
                },
                "▾"
            }
            if is_open() {
                {render_split_menu(&menu_id, &menu_aria_label, align_attr, items, roving, open, trigger_mounted, trigger_id, on_select)}
            }
        }
    }
}
