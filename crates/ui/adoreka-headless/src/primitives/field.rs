//! Accessible form field wrapper linking label, control, description, and error IDs.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_unique_id};

#[derive(Clone, Copy)]
struct FieldCtx {
    control_id: Signal<String>,
    desc_id: Signal<String>,
    error_id: Signal<String>,
    invalid: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Marks the field invalid (`data-invalid`, `aria-invalid`).
    #[props(default)]
    pub invalid: ReadSignal<bool>,
    /// Marks the field disabled (`data-disabled`).
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`], [`Control`], [`Description`], and [`Error`] elements.
    pub children: Element,
}

/// Top-level field container coordinating WAI-ARIA IDs and validation state.
#[component]
pub fn Root(props: RootProps) -> Element {
    let control_id = use_unique_id();
    let desc_id = use_unique_id();
    let error_id = use_unique_id();
    use_context_provider(|| FieldCtx {
        control_id,
        desc_id,
        error_id,
        invalid: props.invalid,
        disabled: props.disabled,
    });

    rsx! {
        div {
            "data-slot": "field",
            "data-invalid": data_flag((props.invalid)()),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text.
    pub children: Element,
}

/// Form label bound to the sibling [`Control`] via `for`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let ctx = use_context::<FieldCtx>();
    let cid = ctx.control_id.read().clone();
    rsx! {
        label {
            r#for: "{cid}",
            "data-slot": "field-label",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Control`].
#[derive(Props, Clone, PartialEq)]
pub struct ControlProps {
    /// Current text value.
    #[props(default)]
    pub value: String,
    /// Placeholder text.
    #[props(default)]
    pub placeholder: String,
    /// HTML input type.
    #[props(default = "text".to_string())]
    pub input_type: String,
    /// Change callback.
    #[props(default)]
    pub on_input: Callback<FormEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Text input wired to the enclosing [`Root`]'s label, description, and error IDs.
#[component]
pub fn Control(props: ControlProps) -> Element {
    let ctx = use_context::<FieldCtx>();
    let cid = ctx.control_id.read().clone();
    let did = ctx.desc_id.read().clone();
    let eid = ctx.error_id.read().clone();
    let is_invalid = (ctx.invalid)();
    let described_by = if is_invalid { format!("{did} {eid}") } else { did };
    rsx! {
        input {
            id: "{cid}",
            r#type: "{props.input_type}",
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            disabled: (ctx.disabled)(),
            aria_invalid: aria_bool(is_invalid),
            aria_describedby: "{described_by}",
            "data-slot": "field-control",
            "data-invalid": data_flag(is_invalid),
            "data-disabled": data_flag((ctx.disabled)()),
            oninput: move |evt| props.on_input.call(evt),
            ..props.attributes,
        }
    }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Helper text.
    pub children: Element,
}

/// Supporting hint text linked to [`Control`] via `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let ctx = use_context::<FieldCtx>();
    let did = ctx.desc_id.read().clone();
    rsx! { p { id: "{did}", "data-slot": "field-description", ..props.attributes, {props.children} } }
}

/// Props for [`Error`].
#[derive(Props, Clone, PartialEq)]
pub struct ErrorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Error message text.
    pub children: Element,
}

/// Validation error message announcing via `role="alert"` when the field is invalid.
#[component]
pub fn Error(props: ErrorProps) -> Element {
    let ctx = use_context::<FieldCtx>();
    if !(ctx.invalid)() {
        return rsx! {};
    }
    let eid = ctx.error_id.read().clone();
    rsx! {
        p {
            id: "{eid}",
            role: "alert",
            "data-slot": "field-error",
            ..props.attributes,
            {props.children}
        }
    }
}
