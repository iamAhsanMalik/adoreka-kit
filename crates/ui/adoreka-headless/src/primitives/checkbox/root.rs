//! Root interactive control for `primitives::checkbox`.

use dioxus::prelude::*;

use super::context::{
    CheckboxChangeReason, CheckboxContext, CheckboxSnapshot, CheckboxState, HiddenInputPlan,
    data_attrs, resolve_hidden_input,
};
use crate::core::dom;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{merge_attributes, use_controlled, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled tri-state value.
    #[props(default)]
    pub checked: ReadSignal<Option<CheckboxState>>,
    /// Initial tri-state value when uncontrolled.
    #[props(default)]
    pub default_checked: CheckboxState,
    /// Forces visual and ARIA state to [`CheckboxState::Indeterminate`] when `true`.
    #[props(default)]
    pub indeterminate: ReadSignal<bool>,
    /// Disables the checkbox when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Prevents state changes while keeping the checkbox focusable.
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    /// Marks the checkbox as required for form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Optional HTML form field name.
    #[props(default)]
    pub name: ReadSignal<String>,
    /// Optional HTML form field value when checked (defaults to `"on"`).
    #[props(default)]
    pub value: Option<ReadSignal<String>>,
    /// Optional value submitted via a hidden input when unchecked.
    #[props(default)]
    pub unchecked_value: Option<String>,
    /// Marks this checkbox as a parent controller for a checkbox group.
    #[props(default)]
    pub parent: ReadSignal<bool>,
    /// Optional associated `<form>` element id.
    #[props(default)]
    pub form: Option<String>,
    /// Fires whenever the checkbox state changes.
    #[props(default)]
    pub on_checked_change: Callback<CheckboxState>,
    /// Optional detailed change callback carrying the change reason.
    #[props(default)]
    pub on_checked_change_details:
        Option<Callback<(CheckboxState, ChangeEventDetails<CheckboxChangeReason>)>>,
    /// Additional HTML attributes forwarded to the checkbox button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements such as [`super::Indicator`].
    #[props(default)]
    pub children: Element,
}

fn build_checkbox_attrs(snapshot: CheckboxSnapshot, extra: Vec<Attribute>) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("role", "checkbox", None, false),
        Attribute::new("aria-checked", snapshot.state.as_aria(), None, false),
        Attribute::new("data-slot", "checkbox", None, false),
        Attribute::new("data-state", snapshot.state.as_state(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::CHECKED, snapshot.state.is_checked());
    push_flag_attr(&mut own, data_attrs::UNCHECKED, snapshot.state == CheckboxState::Unchecked);
    push_flag_attr(&mut own, data_attrs::INDETERMINATE, snapshot.state.is_indeterminate());
    push_flag_attr(&mut own, data_attrs::DISABLED, snapshot.disabled);
    push_flag_attr(&mut own, data_attrs::READONLY, snapshot.read_only);
    push_flag_attr(&mut own, data_attrs::REQUIRED, snapshot.required);
    push_flag_attr(&mut own, data_attrs::PARENT, snapshot.parent);
    if snapshot.disabled {
        own.push(Attribute::new("disabled", "", None, false));
        own.push(Attribute::new("aria-disabled", "true", None, false));
    }
    if snapshot.read_only {
        own.push(Attribute::new("aria-readonly", "true", None, false));
    }
    if snapshot.required {
        own.push(Attribute::new("aria-required", "true", None, false));
    }
    merge_attributes(vec![own, extra])
}

fn render_form_inputs(
    input_id: &str,
    name: &str,
    val: &str,
    unchecked_val: Option<&str>,
    form: Option<&str>,
    snapshot: CheckboxSnapshot,
) -> Element {
    let plan = resolve_hidden_input(Some(name), unchecked_val, snapshot);
    rsx! {
        if !name.is_empty() {
            input {
                r#type: "checkbox",
                id: "{input_id}",
                name: "{name}",
                value: "{val}",
                checked: snapshot.state.is_checked(),
                disabled: snapshot.disabled,
                required: snapshot.required,
                form: form.unwrap_or_default(),
                tabindex: "-1",
                aria_hidden: "true",
                style: "position:absolute;opacity:0;pointer-events:none;width:1px;height:1px;",
            }
        }
        if let HiddenInputPlan::UncheckedFallback { name: hidden_name, value: hidden_val } = plan {
            input {
                r#type: "hidden",
                name: "{hidden_name}",
                value: "{hidden_val}",
                form: form.unwrap_or_default(),
            }
        }
    }
}

/// Interactive `role="checkbox"` control supporting checked, unchecked, and indeterminate states.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (state_sig, set_state) =
        use_controlled(props.checked, props.default_checked, props.on_checked_change);
    let effective = if (props.indeterminate)() { CheckboxState::Indeterminate } else { state_sig() };
    let snapshot = CheckboxSnapshot {
        state: effective,
        disabled: (props.disabled)(),
        read_only: (props.read_only)(),
        required: (props.required)(),
        parent: (props.parent)(),
    };
    let mut ctx_snapshot = use_signal(|| snapshot);
    if ctx_snapshot() != snapshot {
        ctx_snapshot.set(snapshot);
    }
    use_context_provider(move || CheckboxContext { snapshot: ctx_snapshot });

    let generated_id = use_unique_id("checkbox-input");
    let input_id = use_signal(move || generated_id);
    use_effect(move || {
        let cur = ctx_snapshot().state;
        dom::sync_checkbox_input(&input_id.cloned(), cur.is_checked(), cur.is_indeterminate());
    });

    let details_cb = props.on_checked_change_details;
    let merged = build_checkbox_attrs(snapshot, props.attributes);
    let name_str = (props.name)();
    let explicit_val = props.value.map(|v| v());
    let val_str = explicit_val.as_deref().filter(|v| !v.is_empty()).unwrap_or("on").to_owned();
    let form_inputs = render_form_inputs(
        &input_id(),
        &name_str,
        &val_str,
        props.unchecked_value.as_deref(),
        props.form.as_deref(),
        snapshot,
    );

    rsx! {
        button {
            r#type: "button",
            onclick: move |_| {
                if let Some(next) = snapshot.next_state() {
                    if let Some(cb) = details_cb {
                        cb.call((next, ChangeEventDetails::new(CheckboxChangeReason::Click)));
                    }
                    set_state.call(next);
                }
            },
            ..merged,
            {props.children}
        }
        {form_inputs}
    }
}
