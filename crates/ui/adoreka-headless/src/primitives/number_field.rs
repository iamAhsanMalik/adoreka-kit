//! Accessible numeric spinbutton field (`role="spinbutton"`, Arrow/Page/Home/End stepping).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled};

fn normalize_bounds(raw_min: f64, raw_max: f64) -> (Option<f64>, Option<f64>) {
    let min = raw_min.is_finite().then_some(raw_min);
    let max = raw_max.is_finite().then_some(raw_max);
    match (min, max) {
        (Some(lo), Some(hi)) if lo > hi => (Some(hi), Some(lo)),
        pair => pair,
    }
}

fn clamp_opt(v: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let out = if v.is_finite() { v } else { 0.0 };
    let out = min.map_or(out, |lo| out.max(lo));
    let out = max.map_or(out, |hi| out.min(hi));
    if out.to_bits() == (-0.0_f64).to_bits() { 0.0 } else { out }
}

fn round_to_step_precision(value: f64, step: f64) -> f64 {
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

fn parse_finite(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}

#[derive(Clone, Copy)]
struct NumberFieldCtx {
    value: Memo<f64>,
    set_value: Callback<f64>,
    min: Signal<Option<f64>>,
    max: Signal<Option<f64>>,
    step: Signal<f64>,
    disabled: ReadSignal<bool>,
}

impl NumberFieldCtx {
    fn clamp(&self, v: f64) -> f64 {
        clamp_opt(v, *self.min.peek(), *self.max.peek())
    }

    fn adjust_from(&self, base: f64, delta: f64) -> Option<f64> {
        if (self.disabled)() {
            return None;
        }
        let step = *self.step.peek();
        let next = self.clamp(round_to_step_precision(base + delta, step));
        self.set_value.call(next);
        Some(next)
    }

    fn adjust(&self, delta: f64) {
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
    let (value, set_value) = use_controlled(props.value, initial, props.on_value_change);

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

fn handle_input_keydown(
    evt: &KeyboardEvent,
    ctx: NumberFieldCtx,
    mut draft: Signal<String>,
    editing: Signal<bool>,
    mut commit_draft: impl FnMut(),
) {
    if (ctx.disabled)() {
        return;
    }
    let (lo, hi, step) = (*ctx.min.peek(), *ctx.max.peek(), *ctx.step.peek());
    let (mut delta, mut jump) = (None, None);
    match evt.key() {
        Key::Named(NamedKey::Enter) => return commit_draft(),
        Key::Named(NamedKey::ArrowUp) => delta = Some(step),
        Key::Named(NamedKey::ArrowDown) => delta = Some(-step),
        Key::Named(NamedKey::PageUp) => delta = Some(step * 10.0),
        Key::Named(NamedKey::PageDown) => delta = Some(-step * 10.0),
        Key::Named(NamedKey::Home) => jump = lo,
        Key::Named(NamedKey::End) => jump = hi,
        _ => {}
    }
    if let Some(target) = jump {
        evt.prevent_default();
        ctx.set_value.call(target);
        draft.set(format!("{target}"));
    } else if let Some(d) = delta {
        evt.prevent_default();
        let base = if *editing.peek() {
            parse_finite(&draft.peek()).unwrap_or_else(|| (ctx.value)())
        } else {
            (ctx.value)()
        };
        if let Some(next) = ctx.adjust_from(base, d) {
            draft.set(format!("{next}"));
        }
    }
}

/// Numeric text input exposing `role="spinbutton"` and `aria-value*` attributes.
#[component]
pub fn Input(props: InputProps) -> Element {
    let ctx = use_context::<NumberFieldCtx>();
    let cur = (ctx.value)();
    let min = *ctx.min.read();
    let max = *ctx.max.read();
    let is_disabled = (ctx.disabled)();
    let mut draft = use_signal(|| format!("{cur}"));
    let mut editing = use_signal(|| false);
    let mut last_bits = use_signal(|| cur.to_bits());
    use_effect(move || {
        let next = (ctx.value)();
        let bits = next.to_bits();
        if *last_bits.peek() != bits {
            last_bits.set(bits);
            draft.set(format!("{next}"));
        }
    });
    let mut commit_draft = move || {
        if (ctx.disabled)() {
            return;
        }
        let next = parse_finite(&draft.peek()).map_or_else(
            || (ctx.value)(),
            |n| {
                let c = ctx.clamp(n);
                ctx.set_value.call(c);
                c
            },
        );
        draft.set(format!("{next}"));
    };
    let display_value = if *editing.read() { draft.read().clone() } else { format!("{cur}") };
    rsx! {
        input {
            r#type: "text",
            inputmode: "decimal",
            role: "spinbutton",
            aria_label: props.aria_label,
            aria_valuemin: min.map(|v| v.to_string()),
            aria_valuemax: max.map(|v| v.to_string()),
            aria_valuenow: "{cur}",
            disabled: is_disabled,
            value: "{display_value}",
            "data-slot": "number-field-input",
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| {
                editing.set(true);
                draft.set(format!("{}", (ctx.value)()));
            },
            oninput: move |evt| if !(ctx.disabled)() { draft.set(evt.value()); },
            onblur: move |_| {
                commit_draft();
                editing.set(false);
            },
            onkeydown: move |evt: KeyboardEvent| handle_input_keydown(&evt, ctx, draft, editing, commit_draft),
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
    let at_max = ctx.max.read().is_some_and(|hi| (ctx.value)() >= hi);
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
    let at_min = ctx.min.read().is_some_and(|lo| (ctx.value)() <= lo);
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
