//! Accessible checkbox primitives (`Checked`, `Unchecked`, `Indeterminate`).

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, dom, use_controlled, use_unique_id};

/// Tri-state checkbox value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Selected (`aria-checked="true"`).
    Checked,
    /// Deselected (`aria-checked="false"`).
    #[default]
    Unchecked,
    /// Partially selected (`aria-checked="mixed"`).
    Indeterminate,
}

impl CheckboxState {
    /// Returns the ARIA `aria-checked` string value.
    pub const fn as_aria(self) -> &'static str {
        match self {
            Self::Checked => "true",
            Self::Unchecked => "false",
            Self::Indeterminate => "mixed",
        }
    }

    /// Returns the `data-state` attribute token.
    pub const fn as_state(self) -> &'static str {
        match self {
            Self::Checked => "checked",
            Self::Unchecked => "unchecked",
            Self::Indeterminate => "indeterminate",
        }
    }
}

#[derive(Clone, Copy)]
struct CheckboxCtx {
    state: Memo<CheckboxState>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled checked state.
    pub checked: ReadSignal<Option<CheckboxState>>,
    /// Default unchecked/checked state when uncontrolled.
    #[props(default)]
    pub default_checked: CheckboxState,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Marks the checkbox required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Optional hidden `<input>` form field name.
    #[props(default)]
    pub name: ReadSignal<String>,
    /// Optional form field value (defaults to `"on"`).
    #[props(default)]
    pub value: Option<ReadSignal<String>>,
    /// Callback invoked when checked state changes.
    #[props(default)]
    pub on_checked_change: Callback<CheckboxState>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Indicator`] element.
    pub children: Element,
}

/// Tri-state checkbox button synced with a hidden native `<input type="checkbox">`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (state, set_state) =
        use_controlled(props.checked, props.default_checked, props.on_checked_change);
    let input_id = use_unique_id();
    let mut btn_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);

    use_context_provider(|| CheckboxCtx { state, disabled: props.disabled });

    use_effect(move || {
        let cur = state();
        dom::sync_checkbox_input(
            &input_id.cloned(),
            cur == CheckboxState::Checked,
            cur == CheckboxState::Indeterminate,
        );
    });

    let cur = state();
    let is_disabled = (props.disabled)();
    let field_value = props.value.map_or_else(|| "on".to_owned(), |v| v.read().clone());

    rsx! {
        button {
            r#type: "button",
            role: "checkbox",
            "data-slot": "checkbox",
            "data-state": cur.as_state(),
            "data-checked": data_flag(cur == CheckboxState::Checked),
            "data-unchecked": data_flag(cur == CheckboxState::Unchecked),
            "data-indeterminate": data_flag(cur == CheckboxState::Indeterminate),
            "data-disabled": data_flag(is_disabled),
            aria_checked: cur.as_aria(),
            aria_required: if (props.required)() { "true" } else { "false" },
            disabled: is_disabled,
            onmounted: move |evt| btn_ref.set(Some(evt.data())),
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Enter) {
                    evt.prevent_default();
                }
            },
            onclick: move |_| {
                let next = match state() {
                    CheckboxState::Checked => CheckboxState::Unchecked,
                    CheckboxState::Unchecked | CheckboxState::Indeterminate => CheckboxState::Checked,
                };
                set_state.call(next);
                if let Some(node) = btn_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },
            ..props.attributes,
            {props.children}
        }
        input {
            id: "{input_id}",
            r#type: "checkbox",
            tabindex: "-1",
            aria_hidden: "true",
            name: props.name,
            value: "{field_value}",
            disabled: is_disabled,
            required: (props.required)(),
            checked: cur == CheckboxState::Checked,
            style: "transform: translateX(-100%); position: absolute; pointer-events: none; opacity: 0; margin: 0; width: 0; height: 0;",
        }
    }
}

/// Props for [`Indicator`].
#[derive(Props, Clone, PartialEq)]
pub struct IndicatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Checkmark or indeterminate glyph.
    pub children: Element,
}

/// Renders its children while the parent [`Root`] is `Checked` or `Indeterminate`.
#[component]
pub fn Indicator(props: IndicatorProps) -> Element {
    let ctx = use_context::<CheckboxCtx>();
    let cur = (ctx.state)();
    let is_disabled = (ctx.disabled)();
    rsx! {
        span {
            "data-slot": "checkbox-indicator",
            "data-state": cur.as_state(),
            "data-disabled": data_flag(is_disabled),
            aria_hidden: "true",
            ..props.attributes,
            if cur != CheckboxState::Unchecked {
                {props.children}
            }
        }
    }
}
