//! Accessible toggle button group primitives with roving tabindex (`role="group"`).

use std::collections::HashSet;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    Orientation, RovingState, data_flag, merge_attributes, use_controlled, use_roving_state,
};

#[derive(Clone, Copy)]
struct ToggleGroupCtx {
    pressed: Memo<HashSet<usize>>,
    horizontal: ReadSignal<bool>,
    roving_loop: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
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
    #[props(default)]
    pub allow_multiple_pressed: ReadSignal<bool>,
    /// Horizontal layout/arrow axis when `true`, vertical when `false`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub horizontal: ReadSignal<bool>,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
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
    let roving = use_roving_state(0);
    let allow_multiple = props.allow_multiple_pressed;

    let toggle = use_callback(move |idx: usize| {
        let mut next = pressed();
        if next.contains(&idx) {
            next.remove(&idx);
        } else {
            if !allow_multiple() {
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
        roving,
        toggle,
    });

    let orientation =
        if (props.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };

    rsx! {
        div {
            role: "group",
            "data-slot": "toggle-group",
            "data-orientation": orientation.as_str(),
            "data-multiple": data_flag(allow_multiple()),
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
    let ctx = use_context::<ToggleGroupCtx>();
    let is_pressed = ctx.pressed.read().contains(&props.index);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let item_id_sig = use_signal(|| ctx.roving.item_id(props.index));
    use_sync_explicit_id(item_id_sig, &props.attributes);
    let item_id = item_id_sig.read().clone();
    ctx.roving.register(props.index, item_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let orientation =
        if (ctx.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", item_id, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if is_pressed { "true" } else { "false" },
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "toggle-group-item",
            "data-orientation": orientation.as_str(),
            "data-state": if is_pressed { "on" } else { "off" },
            "data-pressed": data_flag(is_pressed),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |_| {
                if (ctx.disabled)() || (props.disabled)() {
                    return;
                }
                ctx.roving.focus_index(props.index);
                ctx.toggle.call(props.index);
            },
            onkeydown: move |evt: KeyboardEvent| {
                let delta = match ((ctx.horizontal)(), evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => 1,
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => -1,
                    (_, Key::Named(NamedKey::Home)) => {
                        evt.prevent_default();
                        ctx.roving.focus_first();
                        return;
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        evt.prevent_default();
                        ctx.roving.focus_last();
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                ctx.roving.focus_move(props.index, delta, (ctx.roving_loop)());
            },
            ..merged,
            {props.children}
        }
    }
}
