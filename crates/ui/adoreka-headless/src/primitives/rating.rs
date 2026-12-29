//! Accessible star/score rating primitives (`role="radiogroup"`, `role="radio"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, merge_attributes, use_controlled, use_roving_state,
};

/// Returns the 1-based rating item value that should hold `tabindex="0"`.
///
/// Guarantees a valid keyboard entry stop even when `current` is `0.0` or a half-step (`2.5`).
fn active_tab_stop(current: f64, max: usize) -> usize {
    let max_safe = max.max(1);
    if !current.is_finite() || current < 1.0 {
        return 1;
    }
    let ceil_val = current.ceil();
    // ceil_val is finite and >= 1.0, clamped to [1.0, max_safe as f64] before casting.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    let stop = ceil_val.clamp(1.0, max_safe as f64) as usize;
    stop.clamp(1, max_safe)
}

#[derive(Clone, Copy)]
struct RatingCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    max: Signal<usize>,
    allow_half: Signal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled rating value.
    pub value: ReadSignal<Option<f64>>,
    /// Default rating value when uncontrolled.
    #[props(default = 0.0)]
    pub default_value: f64,
    /// Maximum number of rating items.
    #[props(default = 5)]
    pub max: usize,
    /// Enables half-step keyboard increments (`0.5`).
    #[props(default = false)]
    pub allow_half: bool,
    /// Disables interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Accessible label for the rating group.
    #[props(default = "Rating".to_string())]
    pub aria_label: String,
    /// Callback invoked when the rating value changes.
    #[props(default)]
    pub on_value_change: Callback<f64>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] buttons.
    pub children: Element,
}

fn sanitize_rating(v: f64, max_f: f64) -> f64 {
    if v.is_finite() { v.clamp(0.0, max_f) } else { 0.0 }
}

/// Top-level rating radio group (`role="radiogroup"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let max_prop = props.max.max(1);
    let allow_half_prop = props.allow_half;
    let mut max = use_signal(|| max_prop);
    let mut allow_half = use_signal(|| allow_half_prop);
    use_effect(use_reactive!(|(max_prop, allow_half_prop)| {
        if *max.peek() != max_prop {
            max.set(max_prop);
        }
        if *allow_half.peek() != allow_half_prop {
            allow_half.set(allow_half_prop);
        }
    }));

    // Precision is exact for realistic rating scales.
    #[allow(clippy::cast_precision_loss)]
    let max_f = max_prop as f64;
    let initial = sanitize_rating(props.default_value, max_f);
    let (raw_value, set_value) = use_controlled(props.value, initial, props.on_value_change);
    let value = use_memo(move || {
        // Precision is exact for realistic rating scales.
        #[allow(clippy::cast_precision_loss)]
        let cur_max_f = (*max.read()).max(1) as f64;
        sanitize_rating(raw_value(), cur_max_f)
    });
    let roving = use_roving_state(0);

    use_effect(move || {
        let cur = value();
        let cur_max = *max.read();
        let target_idx = active_tab_stop(cur, cur_max).saturating_sub(1);
        roving.set_focused(target_idx);
    });

    use_context_provider(|| RatingCtx {
        value,
        set_value,
        max,
        allow_half,
        disabled: props.disabled,
        roving,
    });

    rsx! {
        div {
            role: "radiogroup",
            aria_label: "{props.aria_label}",
            "data-slot": "rating",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// One-based rating value represented by this item.
    pub value: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Star or glyph content.
    pub children: Element,
}

fn handle_rating_keydown(ctx: &RatingCtx, idx: usize, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let current = (ctx.value)();
    let max_val = (*ctx.max.peek()).max(1);
    let half = *ctx.allow_half.peek();
    let step = if half { 0.5 } else { 1.0 };
    // Precision is exact for realistic rating scales.
    #[allow(clippy::cast_precision_loss)]
    let max_f = max_val as f64;
    let (next_val, delta) = match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => {
            ((current + step).clamp(0.0, max_f), Some(1isize))
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => {
            ((current - step).clamp(0.0, max_f), Some(-1isize))
        }
        Key::Named(NamedKey::Home) => (0.0, None),
        Key::Named(NamedKey::End) => (max_f, None),
        _ => return,
    };
    evt.prevent_default();
    ctx.set_value.call(next_val);
    let target_idx = active_tab_stop(next_val, max_val).saturating_sub(1);
    if target_idx == idx {
        ctx.roving.focus_index(target_idx);
    } else if let Some(d) = delta
        && !half
    {
        ctx.roving.focus_move(idx, d, false);
    } else {
        ctx.roving.focus_index(target_idx);
    }
}

/// Individual rating radio option (`role="radio"`, `aria-checked`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<RatingCtx>();
    let current = (ctx.value)();
    let max_val = (*ctx.max.read()).max(1);
    let idx = props.value.saturating_sub(1);
    let mut item_id = use_signal(|| ctx.roving.item_id(idx));
    let expected_id = ctx.roving.item_id(idx);
    use_effect(use_reactive!(|(expected_id,)| {
        if *item_id.peek() != expected_id {
            item_id.set(expected_id);
        }
    }));
    use_sync_explicit_id(item_id, &props.attributes);
    let is_disabled = (ctx.disabled)();
    ctx.roving.register(idx, item_id.read().clone(), is_disabled);

    let half = *ctx.allow_half.read();
    // Precision is exact for realistic rating scales.
    #[allow(clippy::cast_precision_loss)]
    let item_f = props.value as f64;
    let is_filled = current >= item_f;
    let is_half = half && (current - (item_f - 0.5)).abs() < 1e-6;
    let is_checked = (current - item_f).abs() < 0.01 || is_half;
    let tab_index = if active_tab_stop(current, max_val) == props.value { 0 } else { -1 };
    let label = if is_half {
        format!("{} out of {max_val}", item_f - 0.5)
    } else {
        format!("{} out of {max_val}", props.value)
    };
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", item_id.read().clone(), None, false)],
        props.attributes,
    ]);

    rsx! {
        button {
            r#type: "button",
            role: "radio",
            aria_label: "{label}",
            aria_checked: aria_bool(is_checked),
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "rating-item",
            "data-filled": data_flag(is_filled),
            "data-half": data_flag(is_half),
            onmounted: move |evt| ctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(idx),
            onclick: move |_| {
                if !(ctx.disabled)() {
                    ctx.set_value.call(item_f);
                    ctx.roving.focus_index(idx);
                }
            },
            onkeydown: move |evt: KeyboardEvent| handle_rating_keydown(&ctx, idx, &evt),
            ..merged,
            {props.children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::active_tab_stop;

    #[test]
    fn active_tab_stop_always_selects_valid_item() {
        assert_eq!(active_tab_stop(0.0, 5), 1);
        assert_eq!(active_tab_stop(0.5, 5), 1);
        assert_eq!(active_tab_stop(1.0, 5), 1);
        assert_eq!(active_tab_stop(1.5, 5), 2);
        assert_eq!(active_tab_stop(2.5, 5), 3);
        assert_eq!(active_tab_stop(5.0, 5), 5);
        assert_eq!(active_tab_stop(9.0, 5), 5);
        assert_eq!(active_tab_stop(f64::NAN, 5), 1);
    }
}
