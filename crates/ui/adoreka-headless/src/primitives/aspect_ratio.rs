//! Aspect-ratio container primitive preserving responsive media proportions.

use dioxus::prelude::*;

use crate::core::merge_attributes;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Width-to-height ratio (e.g. `16.0 / 9.0`).
    #[props(default = 1.0)]
    pub ratio: f64,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child media or content.
    pub children: Element,
}

/// Responsive container locking its aspect ratio via CSS `aspect-ratio`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let safe_ratio = if props.ratio.is_finite() && props.ratio > 0.0 { props.ratio } else { 1.0 };
    let merged = merge_attributes(vec![
        vec![Attribute::new(
            "style",
            format!("position: relative; width: 100%; aspect-ratio: {safe_ratio};"),
            None,
            false,
        )],
        props.attributes,
    ]);
    rsx! {
        div {
            "data-slot": "aspect-ratio",
            ..merged,
            {props.children}
        }
    }
}
