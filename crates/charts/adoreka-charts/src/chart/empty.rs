//! Empty-state status component (`chart::Empty`) rendered when a chart scene has no buckets.

use dioxus::prelude::*;

use crate::chart::context::use_chart;

/// Renders an accessible `role="status"` placeholder when the chart has no data (or `force = true`).
#[component]
pub fn Empty(
    #[props(default)] class: String,
    #[props(default = false)] force: bool,
    #[props(default)] children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_chart();
    let is_empty = force || ctx.scene.read().hit_buckets.is_empty();
    if !is_empty {
        return rsx! {};
    }

    rsx! {
        div {
            "data-chart-empty": "",
            role: "status",
            class: "{class}",
            ..attributes,
            if let Some(content) = children {
                {content}
            } else {
                "No data available"
            }
        }
    }
}
