//! Accessible dropdown menu primitives (`role="menu"`, `role="menuitem"`, roving focus).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, dom, roving_next_index, use_controlled, use_global_escape_listener,
    use_outside_dismiss, use_unique_id,
};

#[derive(Clone, Copy)]
struct DropdownMenuCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    root_id: Signal<String>,
    popup_id: Signal<String>,
    focused_index: Signal<usize>,
    item_count: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Disables the menu trigger and items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level dropdown menu container managing open state and dismiss handlers.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);

    use_context_provider(|| DropdownMenuCtx {
        open,
        set_open,
        disabled: props.disabled,
        root_id,
        popup_id,
        focused_index,
        item_count,
    });

    let rid = root_id.read().clone();
    let is_open = open();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "dropdown-menu",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Button toggling the dropdown menu (`aria-haspopup="menu"`, `aria-expanded`).
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<DropdownMenuCtx>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let pid = ctx.popup_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "menu",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            disabled: is_disabled,
            "data-slot": "dropdown-menu-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            onclick: move |_| {
                if !(ctx.disabled)() {
                    let next = !(ctx.open)();
                    ctx.set_open.call(next);
                    if next {
                        ctx.focused_index.set(0);
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Named(NamedKey::ArrowDown)) && !is_disabled {
                    evt.prevent_default();
                    ctx.set_open.call(true);
                    ctx.focused_index.set(0);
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
    /// Child [`Item`] elements.
    pub children: Element,
}

/// Menu popup container exposing `role="menu"`.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<DropdownMenuCtx>();
    use_outside_dismiss(ctx.root_id, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });
    use_global_escape_listener(move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "menu",
            "data-slot": "dropdown-menu-popup",
            "data-state": "open",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static> {
    /// Zero-based index for roving keyboard navigation.
    pub index: usize,
    /// Value emitted via `on_select` when activated.
    pub value: T,
    /// Disables this menu item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked with `value` when activated.
    #[props(default)]
    pub on_select: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Activatable menu item exposing `role="menuitem"` and arrow-key roving focus.
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut ctx = use_context::<DropdownMenuCtx>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });

    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let pid = ctx.popup_id.read().clone();
    let item_id = format!("{pid}-item-{}", props.index);
    let val = props.value.clone();

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "dropdown-menu-item",
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| {
                if !is_disabled {
                    props.on_select.call(val.clone());
                    ctx.set_open.call(false);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.read();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        Some(roving_next_index(props.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        Some(roving_next_index(props.index, count, -1, true))
                    }
                    Key::Named(NamedKey::Home) => Some(0),
                    Key::Named(NamedKey::End) => Some(count.saturating_sub(1)),
                    _ => None,
                };
                if let Some(target) = next {
                    evt.prevent_default();
                    ctx.focused_index.set(target);
                    dom::focus_element_by_id(&format!("{pid}-item-{target}"));
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
