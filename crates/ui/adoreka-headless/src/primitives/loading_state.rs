//! Headless loading-state and skeleton placeholder primitives.

use dioxus::prelude::*;

use crate::core::{data_flag, merge_attributes};

/// Accessible loading status region announcing in-progress background work.
#[component]
pub fn LoadingState(
    /// Screen-reader and visible loading label.
    #[props(default = "Loading...".to_owned())]
    label: String,
    /// Uses compact density when `true`.
    #[props(default = false)]
    compact: bool,
    /// Additional attributes forwarded to the status container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        div {
            role: "status",
            aria_live: "polite",
            "data-slot": "loading-state",
            "data-compact": data_flag(compact),
            ..attributes,
            span { "data-slot": "loading-state-indicator", aria_hidden: "true" }
            span { "data-slot": "loading-state-label", {label} }
        }
    }
}

/// Decorative skeleton placeholder hidden from assistive technologies.
#[component]
pub fn Skeleton(
    /// Optional CSS width value (for example `"100%"` or `"12rem"`).
    #[props(default)]
    width: Option<String>,
    /// Optional CSS height value (for example `"1rem"`).
    #[props(default)]
    height: Option<String>,
    /// Renders a fully rounded pill/circle placeholder when `true`.
    #[props(default = false)]
    rounded: bool,
    /// Additional attributes forwarded to the placeholder element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let base_style = match (width, height) {
        (Some(w), Some(h)) => {
            vec![Attribute::new("style", format!("width: {w}; height: {h};"), None, false)]
        }
        (Some(w), None) => vec![Attribute::new("style", format!("width: {w};"), None, false)],
        (None, Some(h)) => vec![Attribute::new("style", format!("height: {h};"), None, false)],
        (None, None) => Vec::new(),
    };
    let merged = merge_attributes(vec![base_style, attributes]);

    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "skeleton",
            "data-rounded": data_flag(rounded),
            ..merged,
        }
    }
}
