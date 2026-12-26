//! Accessible right-click context menu primitives (`role="menu"`, viewport clamping).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    clamp_point_to_viewport, data_flag, dom, roving_next_index, use_controlled,
    use_global_escape_listener, use_outside_dismiss, use_unique_id,
};

#[derive(Clone, Copy)]
struct ContextMenuCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    position: Signal<(i32, i32)>,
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
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level context menu container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let position = use_signal(|| (0i32, 0i32));
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);

    use_context_provider(|| ContextMenuCtx {
        open,
        set_open,
        position,
        popup_id,
        focused_index,
        item_count,
    });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_global_escape_listener(move || {
        if open() {
            set_open.call(false);
        }
    });

    let rid = root_id.read().clone();
    let is_open = open();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "context-menu",
            "data-state": if is_open { "open" } else { "closed" },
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
    /// Region responding to right-click / context-menu events.
    pub children: Element,
}

/// Target surface opening [`Popup`] on `contextmenu` at clamped coordinates.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut ctx = use_context::<ContextMenuCtx>();
    rsx! {
        div {
            "data-slot": "context-menu-trigger",
            oncontextmenu: move |evt: MouseEvent| {
                evt.prevent_default();
                let coords = evt.client_coordinates();
                let clamped = clamp_point_to_viewport(
                    coords.x as i32,
                    coords.y as i32,
                    180.0,
                    160.0,
                    1280.0,
                    800.0,
                    8,
                );
                ctx.position.set(clamped);
                ctx.focused_index.set(0);
                ctx.set_open.call(true);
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

/// Floating context menu panel positioned at the clamped pointer location.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<ContextMenuCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    let (x, y) = *ctx.position.read();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "menu",
            "data-slot": "context-menu-popup",
            "data-state": "open",
            style: "position: fixed; left: {x}px; top: {y}px;",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based index inside the popup.
    pub index: usize,
    /// Disables this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Activation callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label.
    pub children: Element,
}

/// Activatable context menu entry (`role="menuitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<ContextMenuCtx>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });

    let is_disabled = (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let pid = ctx.popup_id.read().clone();
    let item_id = format!("{pid}-item-{}", props.index);

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "context-menu-item",
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| {
                if !is_disabled {
                    props.on_select.call(());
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
