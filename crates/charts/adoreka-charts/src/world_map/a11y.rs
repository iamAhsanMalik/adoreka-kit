//! Visually-hidden accessible summary table for `world_map::Canvas` covering pinned callouts,
//! great-circle routes, proportional markers (capped at 64 entries), choropleth country values
//! (capped at 64 entries with notice), and total navigable country count.
//!
//! Derives rows directly from data signals (`pinned_callouts`, `routes`, `markers`,
//! `country_values`) via `use_memo`, completely decoupled from `ProjectedWorldScene` and camera
//! pan/rotate/hover animation frames.

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::{
    COUNTRIES, MarkerStatus, compass_direction, country_geom_index, distance_km,
    initial_bearing_deg,
};
use dioxus::prelude::*;

use super::context::{WorldMapContext, use_world_map};

const MAX_CHOROPLETH_ROWS: usize = 64;
const MAX_MARKER_ROWS: usize = 64;

#[derive(Clone, PartialEq)]
struct A11yCalloutRow {
    code: String,
    name: String,
    primary_metric: String,
}

#[derive(Clone, PartialEq)]
struct A11yRouteRow {
    id: String,
    label: String,
    distance_km: f64,
    compass: &'static str,
}

#[derive(Clone, PartialEq)]
struct A11yMarkerRow {
    id: String,
    label: String,
    metric: String,
}

#[derive(Clone, PartialEq)]
struct A11ySummary {
    total_countries: usize,
    total_choropleth: usize,
    total_markers: usize,
    callouts: Vec<A11yCalloutRow>,
    routes: Vec<A11yRouteRow>,
    markers: Vec<A11yMarkerRow>,
    choropleth: Vec<(&'static str, f64)>,
}

pub(crate) const fn map_has_a11y_table() -> bool {
    !COUNTRIES.is_empty()
}

#[component]
pub(crate) fn WorldMapA11yTable(table_id: String) -> Element {
    let ctx = use_world_map();
    let summary = use_memo(move || build_a11y_summary(&ctx));

    let data = summary.read();
    let has_rows = !data.callouts.is_empty()
        || !data.routes.is_empty()
        || !data.markers.is_empty()
        || !data.choropleth.is_empty();
    if !has_rows && data.total_countries == 0 {
        return rsx! {};
    }
    let truncated_markers = data.total_markers > MAX_MARKER_ROWS;
    let truncated_choropleth = data.total_choropleth > MAX_CHOROPLETH_ROWS;

    rsx! {
        table {
            id: "{table_id}",
            "data-world-map-a11y-table": "",
            style: crate::SR_ONLY_STYLE,
            caption { "World map markets, routes, markers, and country metrics ({data.total_countries} countries)" }
            thead {
                tr {
                    th { scope: "col", "Entity" }
                    th { scope: "col", "Metric" }
                }
            }
            tbody {
                for c in data.callouts.iter() {
                    tr { key: "sr-c-{c.code}",
                        th { scope: "row", "{c.name} ({c.code})" }
                        td { "{c.primary_metric}" }
                    }
                }
                for r in data.routes.iter() {
                    tr { key: "sr-r-{r.id}",
                        th { scope: "row", "{r.label}" }
                        td { "{format_number(r.distance_km)} km ({r.compass})" }
                    }
                }
                for m in data.markers.iter() {
                    tr { key: "sr-m-{m.id}",
                        th { scope: "row", "{m.label}" }
                        td { "{m.metric}" }
                    }
                }
                for (name, val) in data.choropleth.iter() {
                    tr { key: "sr-v-{name}",
                        th { scope: "row", "{name}" }
                        td { "{format_number(*val)}" }
                    }
                }
                if !has_rows {
                    tr {
                        th { scope: "row", "Countries" }
                        td { "{data.total_countries} available; use arrow keys and Enter to inspect." }
                    }
                }
            }
            if truncated_markers || truncated_choropleth {
                tfoot {
                    if truncated_markers {
                        tr {
                            td { colspan: "2",
                                "Showing first {MAX_MARKER_ROWS} of {data.total_markers} markers."
                            }
                        }
                    }
                    if truncated_choropleth {
                        tr {
                            td { colspan: "2",
                                "Showing top {MAX_CHOROPLETH_ROWS} of {data.total_choropleth} country values."
                            }
                        }
                    }
                }
            }
        }
    }
}

fn build_a11y_summary(ctx: &WorldMapContext) -> A11ySummary {
    let callouts: Vec<A11yCalloutRow> = ctx
        .pinned_callouts
        .read()
        .iter()
        .map(|c| A11yCalloutRow {
            code: c.code.clone(),
            name: c.name.clone(),
            primary_metric: c.primary_metric.clone(),
        })
        .collect();

    let routes: Vec<A11yRouteRow> = ctx
        .routes
        .read()
        .iter()
        .filter(|r| r.from.is_valid() && r.to.is_valid())
        .map(|r| {
            let dist = distance_km(r.from.lon, r.from.lat, r.to.lon, r.to.lat);
            let bearing = initial_bearing_deg(r.from.lon, r.from.lat, r.to.lon, r.to.lat);
            let label =
                r.label.clone().unwrap_or_else(|| format!("{} → {}", r.from.name, r.to.name));
            A11yRouteRow {
                id: r.id.clone(),
                label,
                distance_km: dist,
                compass: compass_direction(bearing),
            }
        })
        .collect();

    let markers_ref = ctx.markers.read();
    let total_markers = markers_ref.len();
    let markers: Vec<A11yMarkerRow> = markers_ref
        .iter()
        .filter(|m| m.lon.is_finite() && m.lat.is_finite())
        .take(MAX_MARKER_ROWS)
        .map(|m| {
            let metric = match (m.value, m.status) {
                (Some(v), None | Some(MarkerStatus::Normal)) => format_number(v),
                (Some(v), Some(s)) => format!("{} ({})", format_number(v), s.as_str()),
                (None, None | Some(MarkerStatus::Normal)) => {
                    format!("{:.2}°, {:.2}°", m.lat, m.lon)
                }
                (None, Some(s)) => s.as_str().to_string(),
            };
            A11yMarkerRow { id: m.id.clone(), label: m.label.clone(), metric }
        })
        .collect();

    let values_ref = ctx.country_values.read();
    let mut by_idx: Vec<(usize, f64)> = Vec::with_capacity(values_ref.len());
    for (name, &val) in values_ref.iter() {
        if !val.is_finite() {
            continue;
        }
        if let Some(idx) = country_geom_index(name)
            && !by_idx.iter().any(|&(existing, _)| existing == idx)
        {
            by_idx.push((idx, val));
        }
    }
    let mut choropleth: Vec<(&'static str, f64)> = by_idx
        .into_iter()
        .filter_map(|(idx, val)| COUNTRIES.get(idx).map(|c| (c.name, val)))
        .collect();
    let total_choropleth = choropleth.len();
    choropleth.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
    choropleth.truncate(MAX_CHOROPLETH_ROWS);

    A11ySummary {
        total_countries: COUNTRIES.len(),
        total_choropleth,
        total_markers,
        callouts,
        routes,
        markers,
        choropleth,
    }
}
