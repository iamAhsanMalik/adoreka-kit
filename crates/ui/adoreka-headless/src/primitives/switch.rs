//! Accessible toggle switch primitives (`role="switch"`).

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

#[derive(Clone, Copy)]
struct SwitchCtx {
    checked: Memo<bool>,
    disabled: ReadSignal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled checked state.
    pub checked: ReadSignal<Option<bool>>,
    /// Default checked state when uncontrolled.
    #[props(default = false)]
    pub default_checked: bool,
    /// Disables user interaction.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Marks the switch required in a form.
    #[props(default)]
    pub required: ReadSignal<bool>,
    /// Form field name.
    #[props(default)]
    pub name: ReadSignal<String>,
    /// Form field value (defaults to `"on"`).
    #[props(default)]
    pub value: Option<ReadSignal<String>>,
    /// Callback fired when toggled.
    #[props(default)]
    pub on_checked_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Thumb`] element.
    pub children: Element,
}

/// Toggle switch button exposing `role="switch"` and `aria-checked`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (checked, set_checked) =
        use_controlled(props.checked, props.default_checked, props.on_checked_change);
    use_context_provider(|| SwitchCtx { checked, disabled: props.disabled });

    let mut btn_ref: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let is_checked = checked();
    let is_disabled = (props.disabled)();
    let field_value = props.value.map_or_else(|| "on".to_owned(), |v| v.read().clone());

    rsx! {
        button {
            r#type: "button",
            role: "switch",
            value: "{field_value}",
            aria_checked: if is_checked { "true" } else { "false" },
            aria_required: if (props.required)() { "true" } else { "false" },
            disabled: is_disabled,
            "data-slot": "switch",
            "data-state": if is_checked { "checked" } else { "unchecked" },
            "data-checked": data_flag(is_checked),
            "data-unchecked": data_flag(!is_checked),
            "data-disabled": if is_disabled { "true" } else { "false" },
            onmounted: move |evt| btn_ref.set(Some(evt.data())),
            onkeydown: move |evt: KeyboardEvent| {
                if evt.key() == Key::Named(NamedKey::Enter) {
                    evt.prevent_default();
                }
            },
            onclick: move |_| {
                set_checked.call(!checked());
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
            r#type: "checkbox",
            aria_hidden: "true",
            tabindex: "-1",
            name: props.name,
            value: "{field_value}",
            checked: is_checked,
            disabled: is_disabled,
            required: (props.required)(),
            style: "transform: translateX(-100%); position: absolute; pointer-events: none; opacity: 0; margin: 0; width: 0; height: 0;",
        }
    }
}

/// Props for [`Thumb`].
#[derive(Props, Clone, PartialEq)]
pub struct ThumbProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional thumb content.
    #[props(default)]
    pub children: Element,
}

/// Movable indicator thumb inside [`Root`].
#[component]
pub fn Thumb(props: ThumbProps) -> Element {
    let ctx = use_context::<SwitchCtx>();
    let is_checked = (ctx.checked)();
    let is_disabled = (ctx.disabled)();
    rsx! {
        span {
            "data-slot": "switch-thumb",
            "data-state": if is_checked { "checked" } else { "unchecked" },
            "data-checked": data_flag(is_checked),
            "data-unchecked": data_flag(!is_checked),
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}
