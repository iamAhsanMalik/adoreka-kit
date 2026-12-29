//! Headless composable `world_map::Legend` component.

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::Continent;
use dioxus::prelude::*;

use super::super::context::use_world_map;
use super::super::style::{
    CHOROPLETH_FILL_VAR, CHOROPLETH_NEGATIVE_OPACITY, CHOROPLETH_NEGATIVE_VAR,
    choropleth_break_intensity, choropleth_opacity,
};

/// Headless legend displaying active choropleth scale bands (when `country_values` are provided)
/// — aligned with SVG and `Canvas2D` fills including negative/diverging and zero entries — or
/// active continent theme swatches.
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
    let theme = *ctx.theme.read();
    let has_negative =
        scene.countries.iter().any(|c| c.value.is_some_and(|v| v.is_finite() && v < 0.0));
    let has_zero = scene.countries.iter().any(|c| c.value.is_some_and(|v| v == 0.0));
    let diverging = scene.choropleth_diverging;
    if !scene.choropleth_breaks.is_empty() || has_negative || has_zero {
        return render_choropleth_legend(
            &scene,
            theme,
            has_negative,
            has_zero,
            diverging,
            &class,
            attributes,
        );
    }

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

fn render_choropleth_legend(
    scene: &adoreka_charts_core::world_map::ProjectedWorldScene,
    theme: adoreka_charts_core::world_map::MapTheme,
    has_negative: bool,
    has_zero: bool,
    diverging: bool,
    class: &str,
    attributes: Vec<Attribute>,
) -> Element {
    let scale_label = scene.choropleth_scale.label();
    let scale_slug = scene.choropleth_scale.as_str();
    let zero_fill = theme.country_fill(Continent::Europe, 0);
    let eff_scale = if diverging {
        adoreka_charts_core::world_map::ChoroplethScale::Diverging
    } else {
        scene.choropleth_scale
    };
    rsx! {
        div {
            "data-world-map-legend": "",
            "data-map-legend-scale": "{scale_slug}",
            role: "group",
            "aria-label": "Choropleth {scale_label} scale legend",
            class: "{class}",
            ..attributes,
            span { "data-map-legend-scale-label": "", "Scale ({scale_label}):" }
            if has_negative && !diverging {
                span { "data-map-legend-item": "negative",
                    span {
                        "data-map-legend-swatch": "",
                        "aria-hidden": "true",
                        style: "background:{CHOROPLETH_NEGATIVE_VAR};opacity:{CHOROPLETH_NEGATIVE_OPACITY:.2};"
                    }
                    "< 0"
                }
            }
            if has_zero && !diverging {
                span { "data-map-legend-item": "zero",
                    span {
                        "data-map-legend-swatch": "",
                        "aria-hidden": "true",
                        style: "background:{zero_fill};"
                    }
                    "0"
                }
            }
            for (idx, val) in scene.choropleth_breaks.iter().enumerate() {
                {
                    let intensity = choropleth_break_intensity(
                        eff_scale,
                        *val,
                        idx,
                        &scene.choropleth_breaks,
                    );
                    let swatch_style = if diverging && *val < 0.0 {
                        format!(
                            "background:{CHOROPLETH_NEGATIVE_VAR};opacity:{:.2};",
                            choropleth_opacity(intensity)
                        )
                    } else if diverging && *val == 0.0 {
                        format!("background:{zero_fill};")
                    } else {
                        format!(
                            "background:{CHOROPLETH_FILL_VAR};opacity:{:.2};",
                            choropleth_opacity(intensity)
                        )
                    };
                    rsx! {
                        span { key: "ch-{idx}", "data-map-legend-item": "break-{idx}",
                            span {
                                "data-map-legend-swatch": "",
                                "aria-hidden": "true",
                                style: "{swatch_style}"
                            }
                            "{format_number(*val)}"
                        }
                    }
                }
            }
        }
    }
}
