//! Accessible form field wrapper linking label, control, description, and error IDs.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, merge_attributes, use_effect_with_cleanup, use_unique_id};

/// Reactive field context shared by [`Root`] and descendant form primitives.
#[derive(Clone, Copy)]
pub struct FieldContext {
    /// DOM ID assigned to the primary [`Control`].
    pub control_id: Signal<String>,
    /// DOM ID assigned to [`Description`] when mounted.
    pub desc_id: Signal<String>,
    /// DOM ID assigned to [`Error`] when mounted.
    pub error_id: Signal<String>,
    /// Reactive invalid validation state.
    pub invalid: ReadSignal<bool>,
    /// Reactive disabled state.
    pub disabled: ReadSignal<bool>,
    /// Reactive required state.
    pub required: ReadSignal<bool>,
    desc_count: Signal<usize>,
    error_count: Signal<usize>,
}

impl FieldContext {
    /// Returns the active space-separated `aria-describedby` ID list, omitting unmounted parts.
    pub fn described_by(self) -> Option<String> {
        let mut ids = Vec::new();
        if *self.desc_count.read() > 0 {
            ids.push(self.desc_id.read().clone());
        }
        if (self.invalid)() && *self.error_count.read() > 0 {
            ids.push(self.error_id.read().clone());
        }
        (!ids.is_empty()).then(|| ids.join(" "))
    }

    /// Returns `true` when at least one [`Description`] is currently mounted.
    pub fn has_description(self) -> bool {
        *self.desc_count.read() > 0
    }

    /// Returns `true` when the field is invalid and an [`Error`] is currently mounted.
    pub fn has_error(self) -> bool {
        (self.invalid)() && *self.error_count.read() > 0
    }
}

/// Returns the enclosing [`FieldContext`] if rendered inside a field [`Root`].
pub fn use_field() -> Option<FieldContext> {
    try_use_context::<FieldContext>()
}

fn use_register_slot(mut count: Signal<usize>, enabled: Option<ReadSignal<bool>>) {
    use_effect_with_cleanup(move || {
        let active = enabled.is_none_or(|sig| sig());
        if active && let Ok(mut g) = count.try_write() {
            *g = g.saturating_add(1);
        }
        move || {
            if active && let Ok(mut g) = count.try_write() {
                *g = g.saturating_sub(1);
            }
        }
    });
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
    /// Marks the field required (`data-required`, `aria-required`).
    #[props(default)]
    pub required: ReadSignal<bool>,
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
    let desc_count = use_signal(|| 0usize);
    let error_count = use_signal(|| 0usize);
    use_context_provider(|| FieldContext {
        control_id,
        desc_id,
        error_id,
        invalid: props.invalid,
        disabled: props.disabled,
        required: props.required,
        desc_count,
        error_count,
    });

    rsx! {
        div {
            "data-slot": "field",
            "data-invalid": data_flag((props.invalid)()),
            "data-disabled": data_flag((props.disabled)()),
            "data-required": data_flag((props.required)()),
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
    let ctx = use_context::<FieldContext>();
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
    /// Optional custom element renderer receiving merged ARIA/state attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Text input wired to the enclosing [`Root`]'s label, description, and error IDs.
#[component]
pub fn Control(props: ControlProps) -> Element {
    let ctx = use_context::<FieldContext>();
    let cid = ctx.control_id.read().clone();
    let is_invalid = (ctx.invalid)();
    let is_disabled = (ctx.disabled)();
    let is_required = (ctx.required)();
    let described_by = ctx.described_by();

    if let Some(render) = props.r#as {
        let mut base_attrs = vec![
            Attribute::new("id", cid, None, false),
            Attribute::new("aria-invalid", aria_bool(is_invalid), None, false),
            Attribute::new("data-slot", "field-control", None, false),
        ];
        if let Some(ids) = described_by {
            base_attrs.push(Attribute::new("aria-describedby", ids, None, false));
        }
        if is_required {
            base_attrs.push(Attribute::new("aria-required", "true", None, false));
            base_attrs.push(Attribute::new("data-required", "", None, false));
        }
        if is_invalid {
            base_attrs.push(Attribute::new("data-invalid", "", None, false));
        }
        if is_disabled {
            base_attrs.push(Attribute::new("data-disabled", "", None, false));
        }
        return render.call(merge_attributes(vec![base_attrs, props.attributes]));
    }

    rsx! {
        input {
            id: "{cid}",
            r#type: "{props.input_type}",
            value: "{props.value}",
            placeholder: "{props.placeholder}",
            disabled: is_disabled,
            required: is_required,
            aria_invalid: aria_bool(is_invalid),
            aria_required: is_required.then_some("true"),
            aria_describedby: described_by,
            "data-slot": "field-control",
            "data-invalid": data_flag(is_invalid),
            "data-disabled": data_flag(is_disabled),
            "data-required": data_flag(is_required),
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
    let ctx = use_context::<FieldContext>();
    use_register_slot(ctx.desc_count, None);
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
    let ctx = use_context::<FieldContext>();
    use_register_slot(ctx.error_count, Some(ctx.invalid));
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
