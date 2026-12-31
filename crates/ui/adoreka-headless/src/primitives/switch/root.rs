//! `Switch::Root` component with controlled/uncontrolled state and form submission.

use dioxus::prelude::*;

use super::context::{
    HIDDEN_INPUT_STYLE, SwitchChangeReason, SwitchCtx, SwitchState, data_attrs, is_toggle_key,
    resolve_form_value, should_render_unchecked_input,
};
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{aria_bool, merge_attributes, use_controlled, use_unique_id};

/// Appends presence-only `data-*` attributes for a [`SwitchState`].
pub(super) fn push_state_data_attrs(attrs: &mut Vec<Attribute>, state: SwitchState) {
    push_flag_attr(attrs, data_attrs::CHECKED, state.checked);
    push_flag_attr(attrs, data_attrs::UNCHECKED, !state.checked);
    push_flag_attr(attrs, data_attrs::DISABLED, state.disabled);
    push_flag_attr(attrs, data_attrs::READONLY, state.read_only);
    push_flag_attr(attrs, data_attrs::REQUIRED, state.required);
}

fn build_root_attributes(id: &str, state: SwitchState, native_button: bool) -> Vec<Attribute> {
    let mut attrs = Vec::with_capacity(11);
    attrs.push(Attribute::new("id", id.to_owned(), None, false));
    attrs.push(Attribute::new("role", "switch", None, false));
    attrs.push(Attribute::new("aria-checked", aria_bool(state.checked), None, false));

    if native_button {
        attrs.push(Attribute::new("type", "button", None, false));
        if state.disabled {
            attrs.push(Attribute::new("disabled", true, None, false));
        }
    } else {
        attrs.push(Attribute::new("tabindex", i64::from(state.tab_index()), None, false));
        if let Some(val) = state.aria_disabled() {
            attrs.push(Attribute::new("aria-disabled", val, None, false));
        }
    }

    if let Some(val) = state.aria_readonly() {
        attrs.push(Attribute::new("aria-readonly", val, None, false));
    }
    if let Some(val) = state.aria_required() {
        attrs.push(Attribute::new("aria-required", val, None, false));
    }

    push_state_data_attrs(&mut attrs, state);
    attrs
}

fn request_toggle(
    state: SwitchState,
    on_checked_change: Option<Callback<(bool, ChangeEventDetails<SwitchChangeReason>)>>,
    set_checked: Callback<bool>,
) {
    let Some(next) = state.next_checked() else {
        return;
    };
    let details = ChangeEventDetails::new(SwitchChangeReason::None);
    if let Some(handler) = on_checked_change {
        handler.call((next, details.clone()));
    }
    if !details.is_canceled() {
        set_checked.call(next);
    }
}

/// Interactive root control for `Switch`.
#[component]
pub fn Root(
    /// Controlled checked state (`None` for uncontrolled mode).
    #[props(default)]
    checked: ReadSignal<Option<bool>>,
    /// Initial checked state in uncontrolled mode.
    #[props(default)]
    default_checked: bool,
    /// Called when the switch attempts to change state.
    #[props(default)]
    on_checked_change: Option<Callback<(bool, ChangeEventDetails<SwitchChangeReason>)>>,
    /// Disables interaction and removes the switch from tab order.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Prevents state changes while keeping the switch focusable.
    #[props(default)]
    read_only: ReadSignal<bool>,
    /// Marks the switch as required for native form validation.
    #[props(default)]
    required: ReadSignal<bool>,
    /// Field name for native HTML form submission.
    #[props(default)]
    name: Option<String>,
    /// Form value submitted when checked (defaults to `"on"`).
    #[props(default)]
    value: Option<String>,
    /// Form value submitted when unchecked (via companion hidden `<input>`).
    #[props(default)]
    unchecked_value: Option<String>,
    /// Optional `<form>` element ID associated with the hidden input(s).
    #[props(default)]
    form: Option<String>,
    /// Renders a native `<button type="button">` instead of `<span>`.
    #[props(default)]
    native_button: bool,
    /// Additional attributes merged onto the root element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Child content (typically [`super::Thumb`]).
    children: Element,
) -> Element {
    let control_id = use_unique_id();
    use_sync_explicit_id(control_id, &attributes);
    let (is_checked, set_checked) =
        use_controlled(checked, default_checked, Callback::new(|_| {}));

    let state = use_memo(move || SwitchState {
        checked: is_checked(),
        disabled: disabled(),
        read_only: read_only(),
        required: required(),
    });
    use_context_provider(|| SwitchCtx { state, control_id });

    let current_state = state();
    let root_id = control_id();
    let merged_attrs = merge_attributes(vec![
        build_root_attributes(&root_id, current_state, native_button),
        attributes,
    ]);

    let on_click = move |_| {
        request_toggle(state(), on_checked_change, set_checked);
    };
    let on_keydown = move |evt: KeyboardEvent| {
        if is_toggle_key(&evt.key()) {
            evt.prevent_default();
            request_toggle(state(), on_checked_change, set_checked);
        }
    };

    let form_value = resolve_form_value(value.as_deref()).to_owned();
    let show_unchecked_hidden =
        should_render_unchecked_input(name.as_deref(), unchecked_value.as_deref(), current_state);

    rsx! {
        if native_button {
            button { ..merged_attrs, onclick: on_click, onkeydown: on_keydown, {children} }
        } else {
            span { ..merged_attrs, onclick: on_click, onkeydown: on_keydown, {children} }
        }

        if let Some(ref field_name) = name {
            input {
                r#type: "checkbox",
                name: "{field_name}",
                value: "{form_value}",
                form: form.clone(),
                checked: current_state.checked,
                disabled: current_state.disabled,
                required: current_state.required,
                tabindex: -1,
                aria_hidden: "true",
                style: "{HIDDEN_INPUT_STYLE}",
            }
            if show_unchecked_hidden {
                if let Some(ref off_value) = unchecked_value {
                    input {
                        r#type: "hidden",
                        name: "{field_name}",
                        value: "{off_value}",
                        form: form.clone(),
                        disabled: current_state.disabled,
                    }
                }
            }
        }
    }
}
