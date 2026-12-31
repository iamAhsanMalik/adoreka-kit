//! `Switch::Root` control with controlled state, ARIA, and HTML form participation.

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::ChangeEventDetails;
use crate::core::{aria_bool, merge_attributes, use_controlled, use_unique_id};

use super::context::{
    HIDDEN_INPUT_STYLE, SwitchChangeReason, SwitchContext, SwitchState, is_toggle_key,
    push_switch_data_attrs, resolve_form_value, should_render_unchecked_input,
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
    /// Fired when checked state changes; call `details.cancel()` to veto.
    #[props(default)]
    pub on_checked_change: Callback<(bool, ChangeEventDetails<SwitchChangeReason>)>,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Prevents toggling while keeping focusability.
    #[props(default)]
    pub read_only: ReadSignal<bool>,
    /// Marks the switch as required for form validation.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Form field name; renders a visually hidden `<input type="checkbox">` when set.
    #[props(default)]
    pub name: Option<String>,
    /// Form value submitted when checked (defaults to `"on"`).
    #[props(default)]
    pub value: Option<String>,
    /// Companion hidden input value submitted when unchecked and enabled.
    #[props(default)]
    pub unchecked_value: Option<String>,
    /// Optional `<form>` element ID.
    #[props(default)]
    pub form: Option<String>,
    /// Renders a native `<button type="button">` instead of `<span>` when `true`.
    #[props(default)]
    pub native_button: bool,
    /// Additional HTML attributes merged onto the root element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Thumb`] content.
    #[props(default)]
    pub children: Element,
}

fn dispatch_toggle(
    state: SwitchState,
    on_checked_change: Callback<(bool, ChangeEventDetails<SwitchChangeReason>)>,
    set_checked: Callback<bool>,
) {
    let Some(next) = state.next_checked() else {
        return;
    };
    let details = ChangeEventDetails::new(SwitchChangeReason::None);
    on_checked_change.call((next, details.clone()));
    if !details.is_canceled() {
        set_checked.call(next);
    }
}

/// Interactive switch control (`role="switch"`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let id_sig = use_unique_id();
    use_sync_explicit_id(id_sig, &props.attributes);
    let (is_checked, set_checked) =
        use_controlled(props.checked, props.default_checked, Callback::new(|_| {}));

    let state = use_memo(move || SwitchState {
        checked: is_checked(),
        disabled: (props.disabled)(),
        read_only: (props.read_only)(),
        required: (props.required)(),
    });
    use_context_provider(|| SwitchContext { state });

    let cur = state();
    let mut base = vec![
        Attribute::new("id", id_sig.read().clone(), None, false),
        Attribute::new("data-slot", "switch", None, false),
    ];
    push_switch_data_attrs(&mut base, cur);
    let merged = merge_attributes(vec![base, props.attributes]);

    let on_change = props.on_checked_change;
    let on_click = move |_| dispatch_toggle(state(), on_change, set_checked);
    let on_keydown = move |evt: KeyboardEvent| {
        if is_toggle_key(&evt.key()) {
            evt.prevent_default();
            dispatch_toggle(state(), on_change, set_checked);
        }
    };
    let form_val = resolve_form_value(props.value.as_deref()).to_owned();
    let emit_off =
        should_render_unchecked_input(props.name.as_deref(), props.unchecked_value.as_deref(), cur);

    rsx! {
        if props.native_button {
            button {
                r#type: "button",
                role: "switch",
                disabled: cur.disabled,
                aria_checked: aria_bool(cur.checked),
                aria_readonly: cur.read_only.then_some("true"),
                aria_required: cur.required.then_some("true"),
                onclick: on_click,
                onkeydown: on_keydown,
                ..merged,
                {props.children}
            }
        } else {
            span {
                role: "switch",
                tabindex: if cur.disabled { "-1" } else { "0" },
                aria_checked: aria_bool(cur.checked),
                aria_disabled: cur.disabled.then_some("true"),
                aria_readonly: cur.read_only.then_some("true"),
                aria_required: cur.required.then_some("true"),
                onclick: on_click,
                onkeydown: on_keydown,
                ..merged,
                {props.children}
            }
        }
        if let Some(ref field_name) = props.name {
            input {
                r#type: "checkbox",
                name: "{field_name}",
                value: "{form_val}",
                form: props.form.clone(),
                checked: cur.checked,
                disabled: cur.disabled,
                required: cur.required,
                tabindex: "-1",
                aria_hidden: "true",
                style: "{HIDDEN_INPUT_STYLE}",
            }
            if emit_off {
                if let Some(ref off_val) = props.unchecked_value {
                    input {
                        r#type: "hidden",
                        name: "{field_name}",
                        value: "{off_val}",
                        form: props.form.clone(),
                    }
                }
            }
        }
    }
}
