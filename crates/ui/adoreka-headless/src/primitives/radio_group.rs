//! Accessible radio group primitives (`radiogroup`, `radio`) with roving tabindex.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, roving_next_index, use_controlled};

#[derive(Clone, Copy)]
struct RadioGroupCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    horizontal: bool,
    roving_loop: bool,
    disabled: ReadSignal<bool>,
    item_count: Signal<usize>,
    focused_index: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled selected radio value.
    pub value: ReadSignal<Option<String>>,
    /// Default selected value when uncontrolled.
    #[props(default)]
    pub default_value: String,
    /// Horizontal navigation axis when `true`, vertical when `false`.
    #[props(default = false)]
    pub horizontal: bool,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = true)]
    pub roving_loop: bool,
    /// Disables every radio option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Marks the radio group required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Callback invoked when selection changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] buttons.
    pub children: Element,
}

/// Top-level radio group container (`role="radiogroup"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let item_count = use_signal(|| 0usize);
    let focused_index = use_signal(|| 0usize);

    use_context_provider(|| RadioGroupCtx {
        value,
        set_value,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        item_count,
        focused_index,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "radiogroup",
            aria_orientation: orientation.as_str(),
            aria_required: if (props.required)() { "true" } else { "false" },
            "data-slot": "radio-group",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside [`Root`].
    pub index: usize,
    /// Unique value submitted when selected.
    pub value: String,
    /// Disables this radio option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option label content.
    pub children: Element,
}

/// Individual radio button (`role="radio"`, `aria-checked`, roving `tabindex`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<RadioGroupCtx>();
    use_hook(move || {
        let next_len = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next_len);
    });

    let is_checked = ctx.value.read().as_str() == props.value;
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if is_checked || *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let val_click = props.value.clone();

    rsx! {
        button {
            r#type: "button",
            role: "radio",
            aria_checked: if is_checked { "true" } else { "false" },
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "radio-group-item",
            "data-state": if is_checked { "checked" } else { "unchecked" },
            "data-checked": data_flag(is_checked),
            "data-unchecked": data_flag(!is_checked),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| ctx.set_value.call(val_click.clone()),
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
