//! Accessible numeric spinbutton field (`role="spinbutton"`, Arrow/Page/Home/End stepping).

use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

mod controls;

pub use controls::{Decrement, DecrementProps, Increment, IncrementProps, Input, InputProps};

fn normalize_bounds(raw_min: f64, raw_max: f64) -> (Option<f64>, Option<f64>) {
    let min = raw_min.is_finite().then_some(raw_min);
    let max = raw_max.is_finite().then_some(raw_max);
    match (min, max) {
        (Some(lo), Some(hi)) if lo > hi => (Some(hi), Some(lo)),
        pair => pair,
    }
}

pub(crate) fn clamp_opt(v: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let out = if v.is_finite() { v } else { 0.0 };
    let out = min.map_or(out, |lo| out.max(lo));
    let out = max.map_or(out, |hi| out.min(hi));
    if out.to_bits() == (-0.0_f64).to_bits() { 0.0 } else { out }
}

pub(crate) fn round_to_step_precision(value: f64, step: f64) -> f64 {
    let s = format!("{step}");
    let (mantissa, exp) = s.split_once(['e', 'E']).unwrap_or((&s, "0"));
    let frac = mantissa.split_once('.').map_or(0_i32, |(_, f)| i32::try_from(f.len()).unwrap_or(0));
    let places = (frac - exp.parse::<i32>().unwrap_or(0)).clamp(0, 12);
    if places == 0 {
        return value;
    }
    let factor = 10_f64.powi(places);
    let rounded = (value * factor).round() / factor;
    if rounded.is_finite() { rounded } else { value }
}

pub(crate) fn parse_finite(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

#[derive(Clone, Copy)]
pub(crate) struct NumberFieldCtx {
    pub(crate) value: Memo<f64>,
    pub(crate) set_value: Callback<f64>,
    pub(crate) min: Signal<Option<f64>>,
    pub(crate) max: Signal<Option<f64>>,
    pub(crate) step: Signal<f64>,
    pub(crate) disabled: ReadSignal<bool>,
}

impl NumberFieldCtx {
    pub(crate) fn clamp(&self, v: f64) -> f64 {
        clamp_opt(v, *self.min.peek(), *self.max.peek())
    }

    pub(crate) fn adjust_from(&self, base: f64, delta: f64) -> Option<f64> {
        if (self.disabled)() {
            return None;
        }
        let step = *self.step.peek();
        let (min, max) = (*self.min.peek(), *self.max.peek());
        let safe_base = clamp_opt(base, min, max);
        let raw = safe_base + delta;
        let next = if raw.is_finite() {
            clamp_opt(round_to_step_precision(raw, step), min, max)
        } else if delta > 0.0 {
            max.unwrap_or(safe_base)
        } else if delta < 0.0 {
            min.unwrap_or(safe_base)
        } else {
            safe_base
        };
        self.set_value.call(next);
        Some(next)
    }

    pub(crate) fn adjust(&self, delta: f64) {
        let _ = self.adjust_from((self.value)(), delta);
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
    let (min, max) = normalize_bounds(props.min, props.max);
    let step = if props.step.is_finite() && props.step > 0.0 { props.step } else { 1.0 };
    let mut min_sig = use_signal(|| min);
    let mut max_sig = use_signal(|| max);
    let mut step_sig = use_signal(|| step);
    use_effect(use_reactive!(|(min, max, step)| {
        if (*min_sig.peek()).map(f64::to_bits) != min.map(f64::to_bits) {
            min_sig.set(min);
        }
        if (*max_sig.peek()).map(f64::to_bits) != max.map(f64::to_bits) {
            max_sig.set(max);
        }
        if step_sig.peek().to_bits() != step.to_bits() {
            step_sig.set(step);
        }
    }));
    let initial = clamp_opt(props.default_value, min, max);
    let (raw_value, set_value) = use_controlled(props.value, initial, props.on_value_change);
    let value = use_memo(move || clamp_opt(raw_value(), *min_sig.read(), *max_sig.read()));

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
