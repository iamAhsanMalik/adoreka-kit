//! Indeterminate loading spinner primitive (`role="status"`).

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible screen-reader announcement label.
    #[props(default = "Loading".to_string())]
    pub label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional content rendered inside the spinner element.
    #[props(default)]
    pub children: Element,
}

/// Accessible indeterminate loading indicator.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        span {
            role: "status",
            aria_label: "{props.label}",
            "data-slot": "spinner",
            ..props.attributes,
            {props.children}
        }
    }
}
