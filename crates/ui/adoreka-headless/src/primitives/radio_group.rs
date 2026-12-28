//! Accessible radio group primitives (`radiogroup`, `radio`) with roving tabindex.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    Orientation, RovingState, aria_bool, data_flag, merge_attributes, use_controlled,
    use_roving_state,
};

#[derive(Clone, Copy)]
struct RadioGroupCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    horizontal: ReadSignal<bool>,
    roving_loop: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
    values: Signal<Vec<Option<String>>>,
    disabled_items: Signal<Vec<bool>>,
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
    #[props(default)]
    pub horizontal: ReadSignal<bool>,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    /// Disables every radio option.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Marks the radio group required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Optional form field name for radio group parity.
    #[props(default)]
    pub name: ReadSignal<String>,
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
    let roving = use_roving_state(0);
    let values = use_signal(Vec::new);
    let disabled_items = use_signal(Vec::new);

    use_context_provider(|| RadioGroupCtx {
        value,
        set_value,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        roving,
        values,
        disabled_items,
    });

    let orientation =
        if (props.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "radiogroup",
            aria_orientation: orientation.as_str(),
            aria_required: if (props.required)() { "true" } else { "false" },
            "data-slot": "radio-group",
            "data-orientation": orientation.as_str(),
            "data-disabled": aria_bool((props.disabled)()),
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

fn clear_radio_slot(mut ctx: RadioGroupCtx, old: usize) {
    if let Ok(mut vals) = ctx.values.try_write()
        && let Some(slot) = vals.get_mut(old)
    {
        *slot = None;
    }
    if let Ok(mut dis) = ctx.disabled_items.try_write()
        && let Some(slot) = dis.get_mut(old)
    {
        *slot = true;
    }
}

fn handle_radio_keydown(ctx: &RadioGroupCtx, idx: usize, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let target = match ((ctx.horizontal)(), evt.key()) {
        (true, Key::Named(NamedKey::ArrowRight)) | (false, Key::Named(NamedKey::ArrowDown)) => {
            ctx.roving.focus_move(idx, 1, (ctx.roving_loop)())
        }
        (true, Key::Named(NamedKey::ArrowLeft)) | (false, Key::Named(NamedKey::ArrowUp)) => {
            ctx.roving.focus_move(idx, -1, (ctx.roving_loop)())
        }
        (_, Key::Named(NamedKey::Home)) => ctx.roving.focus_first(),
        (_, Key::Named(NamedKey::End)) => ctx.roving.focus_last(),
        _ => return,
    };
    evt.prevent_default();
    let target_enabled = ctx.disabled_items.peek().get(target).copied() == Some(false);
    if target_enabled
        && let Some(Some(next_val)) = ctx.values.peek().get(target)
        && ctx.value.peek().as_str() != next_val.as_str()
    {
        ctx.set_value.call(next_val.clone());
    }
}

/// Individual radio button (`role="radio"`, `aria-checked`, roving `tabindex`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<RadioGroupCtx>();
    let idx = props.index;
    let is_checked = ctx.value.read().as_str() == props.value;
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let item_id_sig = use_signal(|| ctx.roving.item_id(idx));
    use_sync_explicit_id(item_id_sig, &props.attributes);
    let item_id = item_id_sig.read().clone();
    ctx.roving.register(idx, item_id.clone(), is_disabled);

    let val_reg = props.value.clone();
    let mut last_idx = use_hook(|| CopyValue::new(idx));
    use_effect(use_reactive!(|(idx, val_reg, is_disabled)| {
        let old = *last_idx.peek();
        if old != idx {
            clear_radio_slot(ctx, old);
            last_idx.set(idx);
        }
        if ctx.values.peek().get(idx).and_then(Option::as_ref) != Some(&val_reg) {
            let mut list = ctx.values.write();
            if list.len() <= idx {
                list.resize(idx + 1, None);
            }
            if let Some(slot) = list.get_mut(idx) {
                *slot = Some(val_reg);
            }
        }
        if ctx.disabled_items.peek().get(idx).copied() != Some(is_disabled) {
            let mut list = ctx.disabled_items.write();
            if list.len() <= idx {
                list.resize(idx + 1, true);
            }
            if let Some(slot) = list.get_mut(idx) {
                *slot = is_disabled;
            }
        }
    }));
    use_drop(move || {
        if let Ok(old) = last_idx.try_peek().map(|g| *g) {
            clear_radio_slot(ctx, old);
        }
    });
    use_effect(use_reactive!(|(is_checked, is_disabled, idx)| {
        if is_checked && !is_disabled {
            ctx.roving.set_focused(idx);
        }
    }));

    let is_tab = if ctx.roving.is_tab_stop(idx) {
        !is_disabled
    } else {
        is_checked && !is_disabled && !ctx.roving.has_enabled_item()
    };
    let tab_index = if is_tab { 0 } else { -1 };
    let val_click = props.value.clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", item_id, None, false)], props.attributes]);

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
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(idx),
            onclick: move |_| {
                if !((ctx.disabled)() || (props.disabled)()) {
                    ctx.roving.set_focused(idx);
                    if ctx.value.peek().as_str() != val_click {
                        ctx.set_value.call(val_click.clone());
                    }
                }
            },
            onkeydown: move |evt: KeyboardEvent| handle_radio_keydown(&ctx, idx, &evt),
            ..merged,
            {props.children}
        }
    }
}
