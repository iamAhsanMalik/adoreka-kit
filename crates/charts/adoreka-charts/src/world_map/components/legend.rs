//! Headless composable `world_map::Legend` component.

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::Continent;
use dioxus::prelude::*;

use super::super::context::use_world_map;

/// Headless legend displaying active choropleth scale bands (when `country_values` are provided)
/// or active continent theme swatches.
#[component]
pub fn Legend(
    #[props(default)] class: String,
    /// Optional custom legend content overriding the default swatches / choropleth scale.
    #[props(default)]
    children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_world_map();
    if let Some(custom) = children {
        return rsx! {
            div {
                "data-world-map-legend": "",
                role: "group",
                "aria-label": "Map theme legend",
                class: "{class}",
                ..attributes,
                {custom}
            }
        };
    }
    let scene = ctx.scene.read();
    if !scene.choropleth_breaks.is_empty() {
        let scale_label = scene.choropleth_scale.label();
        let scale_slug = scene.choropleth_scale.as_str();
        let count = scene.choropleth_breaks.len();
        return rsx! {
            div {
                "data-world-map-legend": "",
                "data-map-legend-scale": "{scale_slug}",
                role: "group",
                "aria-label": "Choropleth {scale_label} scale legend",
                class: "{class}",
                ..attributes,
                span { "data-map-legend-scale-label": "", "Scale ({scale_label}):" }
                for (idx, val) in scene.choropleth_breaks.iter().enumerate() {
                    {
                        let t = if count <= 1 { 1.0 } else { idx as f64 / (count - 1) as f64 };
                        let opacity = format!("{:.2}", 0.36 + t * 0.60);
                        rsx! {
                            span { key: "ch-{idx}", "data-map-legend-item": "break-{idx}",
                                span {
                                    "data-map-legend-swatch": "",
                                    "aria-hidden": "true",
                                    style: "background:var(--dx-accent, #6366f1);opacity:{opacity};"
                                }
                                "{format_number(*val)}"
                            }
                        }
                    }
                }
            }
        };
    }

    let theme = *ctx.theme.read();
    let continents = [
        Continent::NorthAmerica,
        Continent::SouthAmerica,
        Continent::Europe,
        Continent::Africa,
        Continent::Asia,
        Continent::Oceania,
    ];

    rsx! {
        div {
            "data-world-map-legend": "",
            role: "group",
            "aria-label": "Map theme legend",
            class: "{class}",
            ..attributes,
            for (idx, cont) in continents.iter().enumerate() {
                span { key: "leg-{cont.slug()}", "data-map-legend-item": "{cont.slug()}",
                    span {
                        "data-map-legend-swatch": "",
                        "aria-hidden": "true",
                        style: "background:{theme.country_fill(*cont, idx)};"
                    }
                    "{cont.as_str()}"
                }
            }
        }
    }
}
