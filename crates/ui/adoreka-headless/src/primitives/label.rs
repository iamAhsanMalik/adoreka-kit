//! Accessible form field `<label>` primitive.

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// ID of the associated form control (`for` attribute).
    pub html_for: ReadSignal<String>,
    /// Renders a visual required marker (`aria-hidden="true"`) when `true`.
    #[props(default)]
    pub required: bool,
    /// Optional hint text such as `"(optional)"`.
    #[props(default)]
    pub optional_hint: Option<String>,
    /// Additional HTML attributes applied to `<label>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label text or nested markup.
    pub children: Element,
}

/// Accessible label bound to a form control via [`RootProps::html_for`].
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        label {
            r#for: props.html_for,
            "data-slot": "label",
            "data-required": props.required.then_some("true"),
            ..props.attributes,
            {props.children}
            if props.required {
                span { aria_hidden: "true", "data-label-required": "", " *" }
            } else if let Some(hint) = props.optional_hint {
                span { "data-label-optional": "", " {hint}" }
            }
        }
    }
}
