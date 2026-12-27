//! Accessible right-click context menu primitives (`role="menu"`, viewport clamping).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    RovingState, data_flag, use_controlled, use_escape_layer, use_floating_point,
    use_outside_dismiss, use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
struct ContextMenuCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    position: Signal<(f64, f64)>,
    popup_id: Signal<String>,
    roving: RovingState,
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
    let position = use_signal(|| (0.0_f64, 0.0_f64));
    let root_id = use_unique_id();
    let popup_id = use_unique_id();
    let roving = use_roving_state(0);

    use_context_provider(|| ContextMenuCtx { open, set_open, position, popup_id, roving });
    use_outside_dismiss(root_id, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_escape_layer(open, move || {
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
                ctx.position.set((coords.x, coords.y));
                ctx.roving.set_focused(0);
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

/// Floating context menu panel positioned at the viewport-clamped pointer location.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<ContextMenuCtx>();
    let floating = use_floating_point(ctx.open, ctx.position, ctx.popup_id, 8.0);
    if !(ctx.open)() {
        return rsx! {};
    }
    let (x, y) = *ctx.position.read();
    let style = floating.read().as_ref().map_or_else(
        || format!("position:fixed;left:{x:.1}px;top:{y:.1}px;z-index:50;"),
        |pos| pos.style.clone(),
    );
    let pid = ctx.popup_id.read().clone();
    rsx! {
        div {
            id: "{pid}",
            role: "menu",
            "data-slot": "context-menu-popup",
            "data-state": "open",
            style: "{style}",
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
    let ctx = use_context::<ContextMenuCtx>();
    let is_disabled = (props.disabled)();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };

    rsx! {
        button {
            id: "{item_id}",
            r#type: "button",
            role: "menuitem",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "context-menu-item",
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if !is_disabled {
                    props.on_select.call(());
                    ctx.set_open.call(false);
                }
            },
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Named(NamedKey::ArrowDown) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, 1, true);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    evt.prevent_default();
                    ctx.roving.focus_move(props.index, -1, true);
                }
                Key::Named(NamedKey::Home) => {
                    evt.prevent_default();
                    ctx.roving.focus_first();
                }
                Key::Named(NamedKey::End) => {
                    evt.prevent_default();
                    ctx.roving.focus_last();
                }
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}
