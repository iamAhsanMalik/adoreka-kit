//! Accessible numeric spinbutton field (`role="spinbutton"`, Arrow/Page/Home/End stepping).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled};

#[derive(Clone, Copy)]
struct NumberFieldCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    min: Signal<f64>,
    max: Signal<f64>,
    step: Signal<f64>,
    disabled: ReadSignal<bool>,
}

impl NumberFieldCtx {
    fn clamp(&self, v: f64) -> f64 {
        let (min, max) = (*self.min.peek(), *self.max.peek());
        if v.is_finite() { v.clamp(min, max) } else { min.max(0.0).min(max) }
    }

    fn adjust(&self, delta: f64) {
        if !(self.disabled)() {
            let next = self.clamp((self.value)() + delta);
            self.set_value.call(next);
        }
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled numeric value.
    pub value: ReadSignal<Option<f64>>,
    /// Default value when uncontrolled.
    #[props(default = 0.0)]
    pub default_value: f64,
    /// Minimum allowed value.
    #[props(default = f64::NEG_INFINITY)]
    pub min: f64,
    /// Maximum allowed value.
    #[props(default = f64::INFINITY)]
    pub max: f64,
    /// Step increment/decrement amount.
    #[props(default = 1.0)]
    pub step: f64,
    /// Disables input and stepper buttons.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when value changes.
    #[props(default)]
    pub on_value_change: Callback<f64>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`] or stepper controls.
    pub children: Element,
}

/// Top-level numeric field container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let min = if props.min.is_finite() { props.min } else { -1_000_000.0 };
    let max = if props.max.is_finite() && props.max >= min { props.max } else { min + 2_000_000.0 };
    let step = if props.step.is_finite() && props.step > 0.0 { props.step } else { 1.0 };
    let mut min_sig = use_signal(|| min);
    let mut max_sig = use_signal(|| max);
    let mut step_sig = use_signal(|| step);
    use_effect(use_reactive!(|(min, max, step)| {
        if min_sig.peek().to_bits() != min.to_bits() {
            min_sig.set(min);
        }
        if max_sig.peek().to_bits() != max.to_bits() {
            max_sig.set(max);
        }
        if step_sig.peek().to_bits() != step.to_bits() {
            step_sig.set(step);
        }
    }));
    let (value, set_value) =
        use_controlled(props.value, props.default_value.clamp(min, max), props.on_value_change);

    use_context_provider(|| NumberFieldCtx {
        value,
        set_value,
        min: min_sig,
        max: max_sig,
        step: step_sig,
        disabled: props.disabled,
    });

    rsx! {
        div {
            "data-slot": "number-field",
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Decrement`], [`Input`], and [`Increment`] elements.
    pub children: Element,
}

/// Visual/semantic grouping container (`role="group"`).
#[component]
pub fn Group(props: GroupProps) -> Element {
    let ctx = use_context::<NumberFieldCtx>();
    rsx! {
        div {
            role: "group",
            "data-slot": "number-field-group",
            "data-disabled": data_flag((ctx.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Optional accessible label.
    #[props(default)]
    pub aria_label: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Numeric text input exposing `role="spinbutton"` and `aria-value*` attributes.
#[component]
pub fn Input(props: InputProps) -> Element {
    let ctx = use_context::<NumberFieldCtx>();
    let cur = (ctx.value)();
    let min = *ctx.min.read();
    let max = *ctx.max.read();
    let is_disabled = (ctx.disabled)();
    rsx! {
        input {
            r#type: "text",
            inputmode: "decimal",
            role: "spinbutton",
            aria_label: props.aria_label,
            aria_valuemin: "{min}",
            aria_valuemax: "{max}",
            aria_valuenow: "{cur}",
            disabled: is_disabled,
            value: "{cur}",
            "data-slot": "number-field-input",
            "data-disabled": data_flag(is_disabled),
            oninput: move |evt| {
                if !(ctx.disabled)()
                    && let Ok(parsed) = evt.value().trim().parse::<f64>()
                {
                    ctx.set_value.call(ctx.clamp(parsed));
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if (ctx.disabled)() {
                    return;
                }
                let (lo, hi, step) = (*ctx.min.peek(), *ctx.max.peek(), *ctx.step.peek());
                match evt.key() {
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        ctx.adjust(step);
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.adjust(-step);
                    }
                    Key::Named(NamedKey::PageUp) => {
                        evt.prevent_default();
                        ctx.adjust(step * 10.0);
                    }
                    Key::Named(NamedKey::PageDown) => {
                        evt.prevent_default();
                        ctx.adjust(-step * 10.0);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.set_value.call(lo);
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.set_value.call(hi);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Increment`].
#[derive(Props, Clone, PartialEq)]
pub struct IncrementProps {
    /// Accessible button label.
    #[props(default = "Increment".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button stepping the numeric value up by `step`.
#[component]
pub fn Increment(props: IncrementProps) -> Element {
    let ctx = use_context::<NumberFieldCtx>();
    let at_max = (ctx.value)() >= *ctx.max.read();
    let is_disabled = (ctx.disabled)() || at_max;
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            aria_disabled: aria_bool(is_disabled),
            "data-slot": "number-field-increment",
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| ctx.adjust(*ctx.step.peek()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Decrement`].
#[derive(Props, Clone, PartialEq)]
pub struct DecrementProps {
    /// Accessible button label.
    #[props(default = "Decrement".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button stepping the numeric value down by `step`.
#[component]
pub fn Decrement(props: DecrementProps) -> Element {
    let ctx = use_context::<NumberFieldCtx>();
    let at_min = (ctx.value)() <= *ctx.min.read();
    let is_disabled = (ctx.disabled)() || at_min;
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            disabled: is_disabled,
            aria_disabled: aria_bool(is_disabled),
            "data-slot": "number-field-decrement",
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| ctx.adjust(-*ctx.step.peek()),
            ..props.attributes,
            {props.children}
        }
    }
}
