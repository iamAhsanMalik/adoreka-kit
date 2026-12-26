//! Accessible star/score rating primitives (`role="radiogroup"`, `role="radio"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled};

#[derive(Clone, Copy)]
struct RatingCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    max: usize,
    allow_half: bool,
    disabled: ReadSignal<bool>,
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

/// Top-level rating radio group (`role="radiogroup"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let max = props.max.max(1);
    let max_f = max as f64;
    let (value, set_value) =
        use_controlled(props.value, props.default_value.clamp(0.0, max_f), props.on_value_change);

    use_context_provider(|| RatingCtx {
        value,
        set_value,
        max,
        allow_half: props.allow_half,
        disabled: props.disabled,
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

/// Individual rating radio option (`role="radio"`, `aria-checked`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<RatingCtx>();
    let current = (ctx.value)();
    let item_f = props.value as f64;
    let is_filled = current >= item_f;
    let is_checked = (current - item_f).abs() < 0.01;
    let is_disabled = (ctx.disabled)();
    let tab_index = if is_checked || (current < 1.0 && props.value == 1) { 0 } else { -1 };
    let label = format!("{} out of {}", props.value, ctx.max);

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
            onclick: move |_| {
                if !is_disabled {
                    ctx.set_value.call(item_f);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if is_disabled {
                    return;
                }
                let step = if ctx.allow_half { 0.5 } else { 1.0 };
                let max_f = ctx.max as f64;
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => {
                        Some((current + step).clamp(0.0, max_f))
                    }
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => {
                        Some((current - step).clamp(0.0, max_f))
                    }
                    Key::Named(NamedKey::Home) => Some(0.0),
                    Key::Named(NamedKey::End) => Some(max_f),
                    _ => None,
                };
                if let Some(val) = next {
                    evt.prevent_default();
                    ctx.set_value.call(val);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
