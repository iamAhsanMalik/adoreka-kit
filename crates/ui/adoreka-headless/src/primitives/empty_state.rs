//! Headless empty-state status primitive.

use dioxus::prelude::*;

use crate::core::{data_flag, merge_attributes};

/// Semantic empty-state container announcing missing or filtered-out content.
#[component]
pub fn EmptyState(
    /// Short heading summarizing the empty state.
    title: String,
    /// Optional supporting description.
    #[props(default)]
    description: Option<String>,
    /// Optional decorative icon slot.
    #[props(default)]
    icon: Option<Element>,
    /// Optional call-to-action slot.
    #[props(default)]
    action: Option<Element>,
    /// Switches to a compact spacing variant when `true`.
    #[props(default = false)]
    compact: bool,
    /// Additional attributes forwarded to the status container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let merged =
        merge_attributes(vec![vec![Attribute::new("role", "status", None, false)], attributes]);
    rsx! {
        div {
            "data-slot": "empty-state",
            "data-compact": data_flag(compact),
            ..merged,
            if let Some(icon_node) = icon {
                div { "data-slot": "empty-state-icon", aria_hidden: "true", {icon_node} }
            }
            p { "data-slot": "empty-state-title", {title} }
            if let Some(desc) = description {
                p { "data-slot": "empty-state-description", {desc} }
            }
            if let Some(action_node) = action {
                div { "data-slot": "empty-state-action", {action_node} }
            }
        }
    }
}
