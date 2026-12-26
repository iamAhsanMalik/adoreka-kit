//! Visual or semantic separator primitive (`role="separator"` or `"none"`).

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Horizontal divider when `true`, vertical divider when `false`.
    #[props(default = true)]
    pub horizontal: bool,
    /// Marks the divider purely decorative (`role="none"`).
    #[props(default = false)]
    pub decorative: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional inner content.
    #[props(default)]
    pub children: Element,
}

/// Accessible horizontal or vertical divider.
#[component]
pub fn Root(props: RootProps) -> Element {
    let orientation = if props.horizontal { "horizontal" } else { "vertical" };
    rsx! {
        div {
            role: if props.decorative { "none" } else { "separator" },
            aria_orientation: (!props.decorative).then_some(orientation),
            "data-slot": "separator",
            "data-orientation": orientation,
            ..props.attributes,
            {props.children}
        }
    }
}
