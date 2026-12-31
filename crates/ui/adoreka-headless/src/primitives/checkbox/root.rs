//! `Checkbox::Root` component with ARIA, `data-*`, keyboard, and form support.

use dioxus::prelude::*;

use super::context::{
    CheckboxChangeReason, CheckboxContext, CheckboxState, HiddenInputPlan, resolve_hidden_input,
};
use super::data_attrs;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{aria_bool, merge_attributes, use_controlled, use_unique_id};

const HIDDEN_INPUT_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;\
overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;pointer-events:none;";

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled checked state. Omit (or pass `None`) for uncontrolled mode.
    #[props(default)]
    pub checked: ReadSignal<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[props(default)]
    pub default_checked: bool,
    /// Callback fired when the user attempts to toggle the checkbox.
    #[props(default)]
    pub on_checked_change: Option<Callback<(bool, ChangeEventDetails<CheckboxChangeReason>)>>,
    /// Displays the checkbox in a mixed (`aria-checked="mixed"`) state.
    #[props(default)]
    pub indeterminate: ReadSignal<bool>,
    /// Disables user interaction and excludes the hidden input from submission.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Prevents user edits while keeping the checkbox focusable and submittable.
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    /// Marks the checkbox as required for native HTML form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Form field name. When set, renders a visually hidden `<input type="checkbox">`.
    #[props(default)]
    pub name: Option<String>,
    /// Form value submitted when checked (defaults to `"on"`).
    #[props(default)]
    pub value: Option<String>,
    /// Form value submitted when unchecked via a companion `<input type="hidden">`.
    #[props(default)]
    pub unchecked_value: Option<String>,
    /// Marks this checkbox as the select-all parent of a checkbox group.
    #[props(default)]
    pub parent: ReadSignal<bool>,
    /// Optional HTML `form` attribute linking the hidden input to an external form.
    #[props(default)]
    pub form: Option<String>,
    /// Extra global/HTML attributes forwarded onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional child elements (typically [`super::Indicator`]).
    #[props(default)]
    pub children: Element,
}

fn dispatch_toggle(
    state: CheckboxState,
    set_checked: Callback<bool>,
    on_checked_change: Option<Callback<(bool, ChangeEventDetails<CheckboxChangeReason>)>>,
) {
    if !state.is_interactive() {
        return;
    }
    let next_checked = state.next_checked_on_toggle();
    let details = ChangeEventDetails::new(CheckboxChangeReason::None);
    if let Some(handler) = on_checked_change {
        handler.call((next_checked, details.clone()));
    }
    if !details.is_canceled() {
        set_checked.call(next_checked);
    }
}

fn render_hidden_inputs(
    plan: HiddenInputPlan,
    state: CheckboxState,
    form: Option<String>,
) -> Element {
    match plan {
        HiddenInputPlan::None => rsx! {},
        HiddenInputPlan::CheckboxOnly { name, value } => rsx! {
            input {
                r#type: "checkbox",
                name: "{name}",
                value: "{value}",
                checked: state.checked,
                disabled: state.disabled,
                required: state.required,
                form,
                tabindex: "-1",
                aria_hidden: "true",
                style: "{HIDDEN_INPUT_STYLE}",
            }
        },
        HiddenInputPlan::CheckboxAndUnchecked { name, value, unchecked_value } => rsx! {
            input {
                r#type: "checkbox",
                name: "{name}",
                value: "{value}",
                checked: state.checked,
                disabled: state.disabled,
                required: state.required,
                form: form.clone(),
                tabindex: "-1",
                aria_hidden: "true",
                style: "{HIDDEN_INPUT_STYLE}",
            }
            input {
                r#type: "hidden",
                name: "{name}",
                value: "{unchecked_value}",
                form,
            }
        },
    }
}

/// Interactive checkbox root rendering `<span role="checkbox">` plus optional hidden form inputs.
#[component]
pub fn Root(props: RootProps) -> Element {
    let root_id = use_unique_id();
    use_sync_explicit_id(root_id, &props.attributes);
    let (checked_signal, set_checked) =
        use_controlled(props.checked, props.default_checked, Callback::new(|_| {}));

    let state_memo = use_memo(move || CheckboxState {
        checked: checked_signal(),
        indeterminate: (props.indeterminate)(),
        disabled: (props.disabled)(),
        read_only: (props.read_only)(),
        required: (props.required)(),
        parent: (props.parent)(),
    });
    use_context_provider(|| CheckboxContext { state: state_memo });

    let current_state = state_memo();
    let on_checked_change = props.on_checked_change;
    let handle_click = move |_| {
        dispatch_toggle(state_memo(), set_checked, on_checked_change);
    };
    let handle_keydown = move |evt: KeyboardEvent| {
        if matches!(evt.key(), Key::Character(ref ch) if ch == " ") {
            evt.prevent_default();
            dispatch_toggle(state_memo(), set_checked, on_checked_change);
        }
    };

    let tabindex = if current_state.disabled { "-1" } else { "0" };
    let hidden_plan = resolve_hidden_input(
        props.name.as_deref(),
        props.value.as_deref(),
        props.unchecked_value.as_deref(),
        current_state,
    );

    let mut base_attrs = vec![
        Attribute::new("id", root_id(), None, false),
        Attribute::new("role", "checkbox", None, false),
        Attribute::new("tabindex", tabindex, None, false),
        Attribute::new("aria-checked", current_state.aria_checked(), None, false),
        Attribute::new("aria-disabled", aria_bool(current_state.disabled), None, false),
        Attribute::new("aria-readonly", aria_bool(current_state.read_only), None, false),
        Attribute::new("aria-required", aria_bool(current_state.required), None, false),
    ];
    push_flag_attr(&mut base_attrs, data_attrs::CHECKED, current_state.is_data_checked());
    push_flag_attr(&mut base_attrs, data_attrs::UNCHECKED, current_state.is_data_unchecked());
    push_flag_attr(&mut base_attrs, data_attrs::INDETERMINATE, current_state.indeterminate);
    push_flag_attr(&mut base_attrs, data_attrs::DISABLED, current_state.disabled);
    push_flag_attr(&mut base_attrs, data_attrs::READONLY, current_state.read_only);
    push_flag_attr(&mut base_attrs, data_attrs::REQUIRED, current_state.required);
    push_flag_attr(&mut base_attrs, data_attrs::PARENT, current_state.parent);
    let merged_attrs = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        span {
            onclick: handle_click,
            onkeydown: handle_keydown,
            ..merged_attrs,
            {props.children}
        }
        {render_hidden_inputs(hidden_plan, current_state, props.form)}
    }
}
