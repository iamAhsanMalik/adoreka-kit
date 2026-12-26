//! Accessible pressed/unpressed toggle button primitive (`aria-pressed`).

use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled pressed state.
    pub pressed: ReadSignal<Option<bool>>,
    /// Default pressed state when uncontrolled.
    #[props(default = false)]
    pub default_pressed: bool,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when toggled.
    #[props(default)]
    pub on_pressed_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button label or icon content.
    pub children: Element,
}

/// Two-state button exposing `aria-pressed` and `data-state="on"|"off"`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (pressed, set_pressed) =
        use_controlled(props.pressed, props.default_pressed, props.on_pressed_change);
    let is_pressed = pressed();
    let is_disabled = (props.disabled)();

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if is_pressed { "true" } else { "false" },
            disabled: is_disabled,
            "data-slot": "toggle",
            "data-state": if is_pressed { "on" } else { "off" },
            "data-pressed": data_flag(is_pressed),
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| set_pressed.call(!pressed()),
            ..props.attributes,
            {props.children}
        }
    }
}
