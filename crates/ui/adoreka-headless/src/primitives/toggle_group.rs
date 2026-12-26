//! Accessible toggle button group primitives with roving tabindex (`role="group"`).

use std::collections::HashSet;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, roving_next_index, use_controlled};

#[derive(Clone, Copy)]
struct ToggleGroupCtx {
    pressed: Memo<HashSet<usize>>,
    horizontal: bool,
    roving_loop: bool,
    disabled: ReadSignal<bool>,
    focused_index: Signal<usize>,
    item_count: Signal<usize>,
    toggle: Callback<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled set of pressed item indices.
    pub pressed: ReadSignal<Option<HashSet<usize>>>,
    /// Initial pressed set when uncontrolled.
    #[props(default)]
    pub default_pressed: HashSet<usize>,
    /// Allows multiple items to remain pressed simultaneously.
    #[props(default = false)]
    pub allow_multiple_pressed: bool,
    /// Horizontal layout/arrow axis when `true`, vertical when `false`.
    #[props(default = true)]
    pub horizontal: bool,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = true)]
    pub roving_loop: bool,
    /// Disables all items in the group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when the pressed set changes.
    #[props(default)]
    pub on_pressed_change: Callback<HashSet<usize>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] buttons.
    pub children: Element,
}

/// Group of mutually exclusive or multi-select toggle buttons.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (pressed, set_pressed) =
        use_controlled(props.pressed, props.default_pressed, props.on_pressed_change);
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    let allow_multiple = props.allow_multiple_pressed;

    let toggle = use_callback(move |idx: usize| {
        let mut next = pressed();
        if next.contains(&idx) {
            next.remove(&idx);
        } else {
            if !allow_multiple {
                next.clear();
            }
            next.insert(idx);
        }
        set_pressed.call(next);
    });

    use_context_provider(|| ToggleGroupCtx {
        pressed,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        focused_index,
        item_count,
        toggle,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };

    rsx! {
        div {
            role: "group",
            "data-slot": "toggle-group",
            "data-orientation": orientation.as_str(),
            "data-multiple": data_flag(allow_multiple),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside the parent [`Root`].
    pub index: usize,
    /// Disables this individual item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label or icon content.
    pub children: Element,
}

/// Individual toggle button participating in group roving focus.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<ToggleGroupCtx>();
    use_hook(move || {
        let next_len = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next_len);
    });

    let is_pressed = ctx.pressed.read().contains(&props.index);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if is_pressed { "true" } else { "false" },
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "toggle-group-item",
            "data-state": if is_pressed { "on" } else { "off" },
            "data-pressed": data_flag(is_pressed),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| ctx.toggle.call(props.index),
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.peek();
                let delta = match (ctx.horizontal, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => 1,
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => -1,
                    (_, Key::Named(NamedKey::Home)) => {
                        evt.prevent_default();
                        ctx.focused_index.set(0);
                        return;
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        evt.prevent_default();
                        ctx.focused_index.set(count.saturating_sub(1));
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                ctx.focused_index.set(roving_next_index(props.index, count, delta, ctx.roving_loop));
            },
            ..props.attributes,
            {props.children}
        }
    }
}
