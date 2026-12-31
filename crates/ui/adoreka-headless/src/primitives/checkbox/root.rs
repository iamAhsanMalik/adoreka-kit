//! `Checkbox::Root` control with tri-state ARIA, Space toggle, and form inputs.

use dioxus::prelude::keyboard_types::Key;
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::ChangeEventDetails;
use crate::core::{merge_attributes, use_controlled, use_unique_id};

use super::context::{
    CheckboxChangeReason, CheckboxContext, CheckboxState, HIDDEN_INPUT_STYLE, HiddenInputPlan,
    push_checkbox_data_attrs, resolve_hidden_input,
};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled checked state.
    #[props(default)]
    pub checked: ReadSignal<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[props(default)]
    pub default_checked: bool,
    /// Fired on toggle; call `details.cancel()` to veto.
    #[props(default)]
    pub on_checked_change: Callback<(bool, ChangeEventDetails<CheckboxChangeReason>)>,
    /// Renders `aria-checked="mixed"` and `data-indeterminate`.
    #[props(default)]
    pub indeterminate: ReadSignal<bool>,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Prevents edits while remaining focusable.
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    /// Marks checkbox as required for native form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Form field name.
    #[props(default)]
    pub name: Option<String>,
    /// Form value submitted when checked (default `"on"`).
    #[props(default)]
    pub value: Option<String>,
    /// Companion hidden value submitted when unchecked and enabled.
    #[props(default)]
    pub unchecked_value: Option<String>,
    /// Marks this checkbox as the select-all parent of a checkbox group.
    #[props(default)]
    pub parent: ReadSignal<bool>,
    /// Optional `<form>` element ID.
    #[props(default)]
    pub form: Option<String>,
    /// Additional HTML attributes merged onto the root `<span>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Indicator`].
    #[props(default)]
    pub children: Element,
}

fn dispatch_toggle(
    state: CheckboxState,
    set_checked: Callback<bool>,
    on_checked_change: Callback<(bool, ChangeEventDetails<CheckboxChangeReason>)>,
) {
    if !state.is_interactive() {
        return;
    }
    let next = state.next_checked_on_toggle();
    let details = ChangeEventDetails::new(CheckboxChangeReason::None);
    on_checked_change.call((next, details.clone()));
    if !details.is_canceled() {
        set_checked.call(next);
    }
}

/// Interactive checkbox root (`role="checkbox"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let id_sig = use_unique_id();
    use_sync_explicit_id(id_sig, &props.attributes);
    let (checked_sig, set_checked) =
        use_controlled(props.checked, props.default_checked, Callback::new(|_| {}));

    let state = use_memo(move || CheckboxState {
        checked: checked_sig(),
        indeterminate: (props.indeterminate)(),
        disabled: (props.disabled)(),
        read_only: (props.read_only)(),
        required: (props.required)(),
        parent: (props.parent)(),
    });
    use_context_provider(|| CheckboxContext { state });

    let cur = state();
    let mut base = vec![
        Attribute::new("id", id_sig.read().clone(), None, false),
        Attribute::new("data-slot", "checkbox", None, false),
    ];
    push_checkbox_data_attrs(&mut base, cur, true);
    let merged = merge_attributes(vec![base, props.attributes]);

    let on_change = props.on_checked_change;
    let plan = resolve_hidden_input(
        props.name.as_deref(),
        props.value.as_deref(),
        props.unchecked_value.as_deref(),
        cur,
    );

    rsx! {
        span {
            role: "checkbox",
            tabindex: if cur.disabled { "-1" } else { "0" },
            aria_checked: cur.aria_checked(),
            aria_disabled: cur.disabled.then_some("true"),
            aria_readonly: cur.read_only.then_some("true"),
            aria_required: cur.required.then_some("true"),
            onclick: move |_| dispatch_toggle(state(), set_checked, on_change),
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), Key::Character(ref ch) if ch == " ") {
                    evt.prevent_default();
                    dispatch_toggle(state(), set_checked, on_change);
                }
            },
            ..merged,
            {props.children}
        }
        {render_hidden_inputs(plan, cur, props.form)}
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
