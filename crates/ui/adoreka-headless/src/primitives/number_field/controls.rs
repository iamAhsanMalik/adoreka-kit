//! Spinbutton input and stepper button controls for `number_field`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::{NumberFieldCtx, parse_finite};
use crate::core::{aria_bool, data_flag};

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

fn sync_draft_from_ctx(ctx: NumberFieldCtx, mut draft: Signal<String>, mut last_bits: Signal<u64>) {
    let actual = (ctx.value)();
    last_bits.set(actual.to_bits());
    draft.set(format!("{actual}"));
}

fn handle_input_keydown(
    evt: &KeyboardEvent,
    ctx: NumberFieldCtx,
    draft: Signal<String>,
    last_bits: Signal<u64>,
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
        sync_draft_from_ctx(ctx, draft, last_bits);
    } else if let Some(d) = delta {
        evt.prevent_default();
        let base = if *editing.peek() {
            parse_finite(&draft.peek()).unwrap_or_else(|| (ctx.value)())
        } else {
            (ctx.value)()
        };
        if ctx.adjust_from(base, d).is_some() {
            sync_draft_from_ctx(ctx, draft, last_bits);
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
    let commit_draft = move || {
        if (ctx.disabled)() {
            return;
        }
        if let Some(n) = parse_finite(&draft.peek()) {
            ctx.set_value.call(ctx.clamp(n));
        }
        sync_draft_from_ctx(ctx, draft, last_bits);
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
                sync_draft_from_ctx(ctx, draft, last_bits);
            },
            oninput: move |evt| if !(ctx.disabled)() { draft.set(evt.value()); },
            onblur: move |_| {
                commit_draft();
                editing.set(false);
            },
            onkeydown: move |evt: KeyboardEvent| {
                handle_input_keydown(&evt, ctx, draft, last_bits, editing, commit_draft);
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
    let at_max = ctx.max.read().is_some_and(|hi| (ctx.value)() >= hi);
    let is_disabled = (ctx.disabled)() || at_max;
    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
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
            tabindex: "-1",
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
