//! Regional fly-to presets (`MapRegion::ALL`), markers fly-to bar, and linked choropleth chart.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;

/// Region fly-to preset bar calling `wm.fly_to_region(region)` inside `world_map::Root`.
#[component]
pub fn RegionPresetBar() -> Element {
    let mut wm = use_world_map();
    rsx! {
        div { class: "ak-wm-pill-row", role: "group", "aria-label": "Region fly-to presets",
            for region in MapRegion::ALL {
                button {
                    key: "{region.label()}",
                    r#type: "button",
                    class: "ak-wm-pill",
                    onclick: move |_| wm.fly_to_region(*region),
                    "{region.label()}"
                }
            }
        }
    }
}

/// Interactive marker quick-fly chips paired with the selected marker readout.
#[component]
pub fn MarkerReadoutBar(
    markers: Vec<MapMarker>,
    selected: Signal<Option<MarkerClickEvent>>,
) -> Element {
    let mut wm = use_world_map();
    let cur = selected.read().clone();
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-items: center; margin-top: 0.625rem;",
            for m in markers.iter().take(5) {
                {
                    let lon = m.lon;
                    let lat = m.lat;
                    let label = m.label.clone();
                    rsx! {
                        button {
                            key: "{m.id}",
                            r#type: "button",
                            class: "ak-wm-pill",
                            onclick: move |_| wm.fly_to(MapCamera { lon, lat, zoom: 2.8 }),
                            "Fly: {label}"
                        }
                    }
                }
            }
            if let Some(ev) = cur {
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;",
                    "{ev.label} · {ev.value.unwrap_or(0.0):.0} req/s · ({ev.lat:.2}°, {ev.lon:.2}°)"
                }
            }
        }
    }
}

/// Route summary displaying total geodesic distance and estimated transit hours.
#[component]
pub fn RouteSummaryBar(routes: Vec<MapRoute>) -> Element {
    let total_km: f64 =
        routes.iter().map(|r| distance_km(r.from.lon, r.from.lat, r.to.lon, r.to.lat)).sum();
    let total_hrs: f64 = routes
        .iter()
        .map(|r| {
            let km = distance_km(r.from.lon, r.from.lat, r.to.lon, r.to.lat);
            estimated_transit_hours(km, r.mode)
        })
        .sum();
    rsx! {
        div { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-top: 0.5rem;",
            "Active corridors: {routes.len()} · Total geodesic distance: {total_km:.0} km · Est. cumulative transit: {total_hrs:.1} h"
        }
    }
}

/// Linked quarterly ARR `Bar` chart reacting to the clicked country in Choropleth mode.
#[component]
pub fn LinkedCountryChart(country: Option<String>, arr_value: f64) -> Element {
    let label = country.unwrap_or_else(|| "Global Benchmark".to_owned());
    let base = if arr_value > 0.0 { arr_value / 4.0 } else { 2500.0 };
    let series = vec![ChartSeries::new(
        format!("{label} Quarterly ARR ($k)"),
        vec![
            DataPoint::new("Q1", base * 0.78),
            DataPoint::new("Q2", base * 0.94),
            DataPoint::new("Q3", base * 1.08),
            DataPoint::new("Q4", base * 1.20),
        ],
    )];
    rsx! {
        div { style: "margin-top: 0.875rem; padding-top: 0.75rem; border-top: 1px solid var(--kit-border);",
            chart::Root {
                kind: ChartKind::Bar,
                height: 180.0,
                series,
                y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                chart::Header {
                    chart::Title { "Linked ARR Breakdown: {label}" }
                }
                chart::Canvas {}
                chart::Tooltip {}
            }
        }
    }
}

/// Right-click context action readout rendered when `on_context_menu` fires.
#[component]
pub fn ContextLogBar(
    mut menu_event: Signal<Option<MapContextMenuEvent>>,
    mut log_text: Signal<String>,
) -> Element {
    let cur = menu_event.read().clone();
    let mut wm = use_world_map();
    rsx! {
        if let Some(ev) = cur {
            div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-items: center; margin-top: 0.5rem; padding: 0.5rem 0.75rem; border: 1px solid var(--kit-border); border-radius: 6px; background: var(--kit-surface-subtle);",
                span { style: "font-size: 0.75rem; font-weight: 600;", "Context ({ev.lat:.2}°, {ev.lon:.2}°):" }
                button {
                    r#type: "button",
                    class: "ak-wm-pill",
                    onclick: move |_| {
                        wm.fly_to(MapCamera { lon: ev.lon, lat: ev.lat, zoom: 2.5 });
                        log_text.set(format!("Centered at ({:.2}°, {:.2}°)", ev.lat, ev.lon));
                        menu_event.set(None);
                    },
                    "Center Here"
                }
                button {
                    r#type: "button",
                    class: "ak-wm-pill",
                    onclick: move |_| {
                        wm.fly_to(MapCamera::default());
                        log_text.set("Reset camera zoom".to_owned());
                        menu_event.set(None);
                    },
                    "Reset Zoom"
                }
                button { r#type: "button", class: "ak-wm-pill", onclick: move |_| menu_event.set(None), "Dismiss" }
            }
        }
        p { style: "margin: 0.375rem 0 0; font-size: 0.75rem; color: var(--kit-fg-secondary);", "Action log: {log_text.read()}" }
    }
}
