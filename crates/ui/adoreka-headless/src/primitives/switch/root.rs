//! Root interactive control for `primitives::switch`.

use dioxus::prelude::*;

use super::context::{
    SwitchChangeReason, SwitchContext, SwitchState, data_attrs, is_toggle_key, resolve_form_value,
    should_render_unchecked_input,
};
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{aria_bool, merge_attributes, use_controlled};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled checked state.
    #[props(default)]
    pub checked: ReadSignal<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[props(default)]
    pub default_checked: bool,
    /// Disables the switch when `true`.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Prevents state changes while keeping the control focusable.
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    /// Marks the switch as required for form validation.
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
    /// Optional associated `<form>` element id.
    #[props(default)]
    pub form: Option<String>,
    /// Renders a native `<button type="button">` when `true`, or a `<span role="switch">` otherwise.
    #[props(default = true)]
    pub native_button: bool,
    /// Fires whenever the checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<bool>,
    /// Optional detailed change callback carrying the change reason.
    #[props(default)]
    pub on_checked_change_details: Option<Callback<(bool, ChangeEventDetails<SwitchChangeReason>)>>,
    /// Additional HTML attributes forwarded to the switch element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child elements such as [`super::Thumb`].
    pub children: Element,
}

fn build_switch_attrs(
    state: SwitchState,
    native_button: bool,
    extra: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("role", "switch", None, false),
        Attribute::new("aria-checked", aria_bool(state.checked), None, false),
        Attribute::new("data-slot", "switch", None, false),
        Attribute::new("data-state", state.data_state(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::CHECKED, state.checked);
    push_flag_attr(&mut own, data_attrs::UNCHECKED, !state.checked);
    push_flag_attr(&mut own, data_attrs::DISABLED, state.disabled);
    push_flag_attr(&mut own, data_attrs::READONLY, state.read_only);
    push_flag_attr(&mut own, data_attrs::REQUIRED, state.required);
    if state.disabled {
        own.push(Attribute::new("aria-disabled", "true", None, false));
        if native_button {
            own.push(Attribute::new("disabled", "", None, false));
        }
    }
    if state.read_only {
        own.push(Attribute::new("aria-readonly", "true", None, false));
    }
    if state.required {
        own.push(Attribute::new("aria-required", "true", None, false));
    }
    if !native_button {
        own.push(Attribute::new("tabindex", state.tab_index_str(), None, false));
    }
    merge_attributes(vec![own, extra])
}

fn render_hidden_inputs(
    name: &str,
    form_val: &str,
    unchecked_val: Option<&str>,
    form: Option<&str>,
    state: SwitchState,
) -> Element {
    let show_checked = !name.is_empty() && state.checked && !state.disabled;
    let show_unchecked = should_render_unchecked_input(Some(name), unchecked_val, state);
    rsx! {
        if show_checked {
            input {
                r#type: "hidden",
                name: "{name}",
                value: "{form_val}",
                form: form.unwrap_or_default(),
            }
        }
        if show_unchecked {
            if let Some(uv) = unchecked_val {
                input {
                    r#type: "hidden",
                    name: "{name}",
                    value: "{uv}",
                    form: form.unwrap_or_default(),
                }
            }
        }
    }
}

/// Interactive `role="switch"` toggle control with optional hidden form inputs.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (checked, set_checked) =
        use_controlled(props.checked, props.default_checked, props.on_checked_change);
    let state = SwitchState {
        checked: checked(),
        disabled: (props.disabled)(),
        read_only: (props.read_only)(),
        required: (props.required)(),
    };
    let mut ctx_state = use_signal(|| state);
    if ctx_state() != state {
        ctx_state.set(state);
    }
    use_context_provider(move || SwitchContext { state: ctx_state });

    let details_cb = props.on_checked_change_details;
    let toggle = move |reason: SwitchChangeReason| {
        if let Some(next) = state.next_checked() {
            if let Some(cb) = details_cb {
                cb.call((next, ChangeEventDetails::new(reason)));
            }
            set_checked.call(next);
        }
    };

    let merged = build_switch_attrs(state, props.native_button, props.attributes);
    let name_str = (props.name)();
    let explicit_val = props.value.map(|v| v());
    let form_val = resolve_form_value(explicit_val.as_deref()).to_owned();
    let hidden_inputs = render_hidden_inputs(
        &name_str,
        &form_val,
        props.unchecked_value.as_deref(),
        props.form.as_deref(),
        state,
    );

    if props.native_button {
        return rsx! {
            button {
                r#type: "button",
                onclick: move |_| toggle(SwitchChangeReason::Click),
                ..merged,
                {props.children}
            }
            {hidden_inputs}
        };
    }

    rsx! {
        span {
            onclick: move |_| toggle(SwitchChangeReason::Click),
            onkeydown: move |evt| {
                if is_toggle_key(&evt.key()) {
                    evt.prevent_default();
                    toggle(SwitchChangeReason::Keyboard);
                }
            },
            ..merged,
            {props.children}
        }
        {hidden_inputs}
    }
}
