//! Accessible pressed/unpressed toggle button primitive (`aria-pressed`).

use std::rc::Rc;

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
    /// Optional mounted event handler.
    #[props(default)]
    pub onmounted: Callback<Event<MountedData>>,
    /// Optional focus event handler.
    #[props(default)]
    pub onfocus: Callback<Event<FocusData>>,
    /// Optional keydown event handler.
    #[props(default)]
    pub onkeydown: Callback<Event<KeyboardData>>,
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
    let mut btn_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_pressed = pressed();
    let is_disabled = (props.disabled)();
    let user_onmounted = props.onmounted;

    rsx! {
        button {
            r#type: "button",
            aria_pressed: if is_pressed { "true" } else { "false" },
            disabled: is_disabled,
            "data-slot": "toggle",
            "data-state": if is_pressed { "on" } else { "off" },
            "data-pressed": data_flag(is_pressed),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| {
                btn_ref.set(Some(evt.data()));
                user_onmounted.call(evt);
            },
            onfocus: props.onfocus,
            onkeydown: props.onkeydown,
            onclick: move |_| {
                if (props.disabled)() {
                    return;
                }
                set_pressed.call(!pressed());
                if let Some(node) = btn_ref() {
                    spawn(async move {
                        let _ = node.set_focus(true).await;
                    });
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}
