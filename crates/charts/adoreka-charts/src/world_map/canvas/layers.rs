//! SVG layer rendering helpers for `world_map::Canvas` (countries, routes, proportional markers,
//! and progressive country labels).

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::{
    MapTheme, MarkerStatus, PlacedCountryLabel, ProjectedCountry, ProjectedMarker, ProjectedRoute,
    RouteMode,
};
use dioxus::prelude::*;

use super::super::context::{HoveredMapTarget, WorldMapContext};

pub(super) fn render_countries(
    countries: &[ProjectedCountry],
    active_theme: MapTheme,
    base_stroke: &'static str,
) -> Element {
    rsx! {
        g { "data-world-map-land": "",
            for country in countries.iter() {
                {
                    let has_val = country.value.is_some();
                    let fill = if has_val {
                        "var(--dx-accent, #6366f1)"
                    } else {
                        active_theme.country_fill(country.continent, country.index)
                    };
                    let fill_opacity = if has_val {
                        format!("{:.2}", 0.36 + country.intensity * 0.60)
                    } else {
                        "1".to_string()
                    };
                    rsx! {
                        path {
                            key: "ctry-{country.name}",
                            "data-part": "country",
                            "data-country": "{country.name}",
                            "data-iso2": "{country.iso2}",
                            "data-continent": "{country.continent.slug()}",
                            "data-has-value": if has_val { "true" } else { "false" },
                            d: "{country.d}",
                            fill: "{fill}",
                            fill_opacity: "{fill_opacity}",
                            stroke: "{base_stroke}",
                            stroke_width: "0.55",
                            style: "cursor:pointer;",
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn render_routes(
    routes: &[ProjectedRoute],
    sid: &str,
    mut ctx: WorldMapContext,
    mut active_overlay_key: Signal<Option<String>>,
) -> Element {
    if routes.is_empty() {
        return rsx! {};
    }
    rsx! {
        g { "data-world-map-routes": "",
            for route in routes.iter() {
                {
                    let route_id = route.id.clone();
                    let route_ov_enter = format!("rt-{}", route.id);
                    let route_ov_leave = route_ov_enter.clone();
                    let route_label = route.label.clone();
                    let route_dist = route.distance_km;
                    let route_summary = format!(
                        "{} · {} km · {}° {} · {:.0}h ({})",
                        route.label,
                        format_number(route.distance_km),
                        route.bearing_deg.round() as i64,
                        route.compass,
                        route.transit_hours,
                        route.mode.as_str()
                    );
                    let dash = if route.animated {
                        Some(if route.mode == RouteMode::Sea { "5 4" } else { "8 5" })
                    } else if route.mode == RouteMode::Sea {
                        Some("4 3")
                    } else {
                        None
                    };
                    let anim_style = if route.animated {
                        Some(format!("animation:dx-map-dash-{sid} 2.4s linear infinite;"))
                    } else {
                        None
                    };
                    let stroke_w = format!("{:.2}", route.stroke_width);
                    rsx! {
                        g {
                            key: "rt-{route.id}",
                            "data-world-map-route": "{route.id}",
                            onpointerenter: move |evt| {
                                active_overlay_key.set(Some(route_ov_enter.clone()));
                                if *ctx.show_country_on_hover.peek() {
                                    let pt = evt.client_coordinates();
                                    ctx.set_hovered(
                                        Some(HoveredMapTarget::Route {
                                            id: route_id.clone(),
                                            label: route_label.clone(),
                                            distance_km: route_dist,
                                        }),
                                        Some(route_summary.clone()),
                                        Some((pt.x, pt.y)),
                                    );
                                }
                            },
                            onpointerleave: move |_| {
                                if active_overlay_key.peek().as_deref()
                                    == Some(route_ov_leave.as_str())
                                {
                                    active_overlay_key.set(None);
                                    ctx.clear_hover();
                                }
                            },
                            path {
                                "data-part": "route",
                                "data-animated": if route.animated { "true" } else { "false" },
                                d: "{route.d}",
                                fill: "none",
                                stroke: "{route.color}",
                                stroke_width: "{stroke_w}",
                                stroke_dasharray: dash,
                                stroke_linecap: "round",
                                style: anim_style,
                            }
                            if route.start.visible {
                                circle {
                                    cx: "{route.start.x}",
                                    cy: "{route.start.y}",
                                    r: "3.6",
                                    fill: "{route.color}",
                                    stroke: "var(--dx-chart-surface, #111114)",
                                    stroke_width: "1.2",
                                }
                            }
                            if route.end.visible {
                                circle {
                                    cx: "{route.end.x}",
                                    cy: "{route.end.y}",
                                    r: "3.6",
                                    fill: "{route.color}",
                                    stroke: "var(--dx-chart-surface, #111114)",
                                    stroke_width: "1.2",
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn render_markers(markers: &[ProjectedMarker], sid: &str) -> Element {
    if markers.is_empty() {
        return rsx! {};
    }
    rsx! {
        g { "data-world-map-markers": "",
            for marker in markers.iter() {
                {
                    let status_str = marker
                        .status
                        .unwrap_or(MarkerStatus::Normal)
                        .as_str();
                    let pulse_style = format!(
                        "animation:dx-map-pulse-{sid} 2.2s ease-out infinite;transform-box:fill-box;transform-origin:center;pointer-events:none;"
                    );
                    rsx! {
                        g {
                            key: "mk-{marker.id}",
                            "data-world-map-marker": "{marker.id}",
                            "data-status": "{status_str}",
                            if marker.pulse {
                                circle {
                                    "data-part": "marker-pulse",
                                    cx: "{marker.x:.2}",
                                    cy: "{marker.y:.2}",
                                    r: "{marker.radius:.2}",
                                    fill: "none",
                                    stroke: "{marker.color}",
                                    stroke_width: "1.8",
                                    style: "{pulse_style}",
                                }
                            }
                            circle {
                                "data-part": "marker",
                                "data-marker-id": "{marker.id}",
                                "data-status": "{status_str}",
                                cx: "{marker.x:.2}",
                                cy: "{marker.y:.2}",
                                r: "{marker.radius:.2}",
                                fill: "{marker.color}",
                                fill_opacity: "0.86",
                                stroke: "var(--dx-chart-surface, #111114)",
                                stroke_width: "1.35",
                                style: "cursor:pointer;",
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn render_country_labels(labels: &[PlacedCountryLabel]) -> Element {
    if labels.is_empty() {
        return rsx! {};
    }
    rsx! {
        g {
            "data-world-map-labels": "",
            "aria-hidden": "true",
            style: "pointer-events:none;user-select:none;",
            for lbl in labels.iter() {
                {
                    let font_size = match lbl.tier {
                        0 => "10.0",
                        1 => "9.0",
                        _ => "8.2",
                    };
                    rsx! {
                        text {
                            key: "clbl-{lbl.iso2}-{lbl.name}",
                            "data-part": "country-label",
                            "data-country": "{lbl.name}",
                            "data-iso2": "{lbl.iso2}",
                            "data-tier": "{lbl.tier}",
                            x: "{lbl.x:.1}",
                            y: "{lbl.y:.1}",
                            text_anchor: "middle",
                            dominant_baseline: "central",
                            font_size: "{font_size}",
                            font_weight: "600",
                            fill: "var(--dx-map-label-fg, currentColor)",
                            fill_opacity: "0.88",
                            style: "paint-order:stroke;stroke:var(--dx-map-label-halo, var(--dx-chart-surface, #111114));stroke-width:2.6px;stroke-linejoin:round;",
                            "{lbl.display_name}"
                        }
                    }
                }
            }
        }
    }
}
