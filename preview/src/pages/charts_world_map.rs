//! Modular Charts Page 6: 177-Country 3D Globe / 2D Flat `WorldMap` (1 live stage, 5 scenarios).

use std::collections::HashMap;

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::world_map_snippets;
use crate::charts_data::world_map_api::{
    WORLD_MAP_ANATOMY, WORLD_MAP_DATA_ATTRS, WORLD_MAP_METHODS, WORLD_MAP_PARTS,
    WORLD_MAP_ROOT_PROPS,
};
use crate::charts_data::world_map_data::{
    default_pinned_callouts, demo_custom_metadata, edge_status_markers, skewed_saas_arr,
    supply_chain_routes,
};
use crate::docs_components::DataAttrsTable;

/// Interactive `WorldMap` page covering all 5 scenarios on 1 live map stage.
#[component]
pub fn ChartsWorldMapPage() -> Element {
    let mut scenario = use_signal(|| "search");
    let mut flat = use_signal(|| false);
    let scale_mode = use_signal(|| ChoroplethScale::Log);
    let status_filter = use_signal(|| None::<MarkerStatus>);
    let route_mode = use_signal(|| None::<RouteMode>);
    let mut styled = use_signal(|| true);

    let active = *scenario.read();
    let is_flat = *flat.read();
    let is_styled = *styled.read();
    let cur_scale = *scale_mode.read();
    let cur_status = *status_filter.read();
    let cur_route = *route_mode.read();

    let (styled_code, headless_code) = world_map_snippets(active);
    let country_values = if active == "choropleth" || active == "search" {
        skewed_saas_arr()
    } else {
        HashMap::new()
    };
    let custom_metadata = if active == "search" || active == "choropleth" {
        demo_custom_metadata()
    } else {
        HashMap::new()
    };
    let pinned = if active == "search" { default_pinned_callouts() } else { Vec::new() };
    let markers = if active == "markers" { edge_status_markers(cur_status) } else { Vec::new() };
    let routes =
        if active == "routes" { supply_chain_routes(cur_route, false) } else { Vec::new() };

    rsx! {
        section { id: "world-map-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Geospatial (5 scenarios)",
                title: "177-Country 3D WorldMap",
                description: "Natural Earth 1:110m geospatial engine with 3D Globe & 2D Flat projections, choropleth scales, edge markers, SLERP routes, and region presets (auto_rotate: false per WCAG 2.2.2).",
            }
        }

        section { id: "world-map-live", class: "dx-doc-section",
            PreviewWindow {
                title: "WorldMap Interactive Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Scenario"),
                        DemoControlButton { active: active == "search", on_click: move |()| scenario.set("search"), label: "Search" }
                        DemoControlButton { active: active == "choropleth", on_click: move |()| scenario.set("choropleth"), label: "Choropleth" }
                        DemoControlButton { active: active == "markers", on_click: move |()| scenario.set("markers"), label: "Markers" }
                        DemoControlButton { active: active == "routes", on_click: move |()| scenario.set("routes"), label: "Routes" }
                        DemoControlButton { active: active == "regions", on_click: move |()| scenario.set("regions"), label: "Regions" }
                    }
                    DemoControlGroup {
                        label: Some("Projection"),
                        DemoControlButton { active: !is_flat, on_click: move |()| flat.set(false), label: "3D Globe" }
                        DemoControlButton { active: is_flat, on_click: move |()| flat.set(true), label: "2D Flat" }
                    }
                }),
                ScenarioSubToolbar { active, scale_mode, status_filter, route_mode }
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    world_map::Root {
                        key: if is_flat { "map-flat-{active}" } else { "map-globe-{active}" },
                        initial_projection: if is_flat { MapProjection::Flat } else { MapProjection::Globe },
                        auto_rotate: false,
                        country_values,
                        custom_metadata,
                        choropleth_scale: cur_scale,
                        pinned_callouts: pinned,
                        markers,
                        routes,
                        show_country_labels: active == "regions" || active == "choropleth",
                        world_map::Controls {}
                        world_map::Canvas {}
                        world_map::CountryCard { placement: InspectorPlacement::TopRight }
                        world_map::Legend {}
                        world_map::Tooltip {}
                    }
                }
            }
        }

        WorldMapReferenceSections {}
    }
}

#[component]
fn ScenarioSubToolbar(
    active: &'static str,
    mut scale_mode: Signal<ChoroplethScale>,
    mut status_filter: Signal<Option<MarkerStatus>>,
    mut route_mode: Signal<Option<RouteMode>>,
) -> Element {
    let cur_scale = *scale_mode.read();
    let cur_status = *status_filter.read();
    let cur_route = *route_mode.read();

    rsx! {
        if active == "choropleth" {
            div { class: "ak-wm-pill-row", role: "group", "aria-label": "Choropleth scale",
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scale == ChoroplethScale::Linear { "true" } else { "false" }, onclick: move |_| scale_mode.set(ChoroplethScale::Linear), "Linear" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scale == ChoroplethScale::Log { "true" } else { "false" }, onclick: move |_| scale_mode.set(ChoroplethScale::Log), "Log" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_scale == ChoroplethScale::Quantile { "true" } else { "false" }, onclick: move |_| scale_mode.set(ChoroplethScale::Quantile), "Quantile" }
            }
        } else if active == "markers" {
            div { class: "ak-wm-pill-row", role: "group", "aria-label": "Marker health filter",
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_status.is_none() { "true" } else { "false" }, onclick: move |_| status_filter.set(None), "All (9)" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_status == Some(MarkerStatus::Healthy) { "true" } else { "false" }, onclick: move |_| status_filter.set(Some(MarkerStatus::Healthy)), "Healthy" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_status == Some(MarkerStatus::Degraded) { "true" } else { "false" }, onclick: move |_| status_filter.set(Some(MarkerStatus::Degraded)), "Degraded" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_status == Some(MarkerStatus::Outage) { "true" } else { "false" }, onclick: move |_| status_filter.set(Some(MarkerStatus::Outage)), "Outage" }
            }
        } else if active == "routes" {
            div { class: "ak-wm-pill-row", role: "group", "aria-label": "Route mode filter",
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_route.is_none() { "true" } else { "false" }, onclick: move |_| route_mode.set(None), "All Modes" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_route == Some(RouteMode::Sea) { "true" } else { "false" }, onclick: move |_| route_mode.set(Some(RouteMode::Sea)), "Sea" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_route == Some(RouteMode::Air) { "true" } else { "false" }, onclick: move |_| route_mode.set(Some(RouteMode::Air)), "Air" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_route == Some(RouteMode::Express) { "true" } else { "false" }, onclick: move |_| route_mode.set(Some(RouteMode::Express)), "Express" }
            }
        }
    }
}

#[component]
fn WorldMapReferenceSections() -> Element {
    rsx! {
        section { id: "worldmap-parts", class: "dx-doc-section",
            h2 { class: "dx-h2", "Anatomy & Parts" }
            CodeBlock { title: "Anatomy", code: WORLD_MAP_ANATOMY }
            PartsTable { rows: WORLD_MAP_PARTS }
        }
        section { id: "worldmap-props", class: "dx-doc-section",
            h2 { class: "dx-h2", "Props Reference" }
            PropsTable { rows: WORLD_MAP_ROOT_PROPS }
        }
        section { id: "worldmap-attrs", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            DataAttrsTable { rows: WORLD_MAP_DATA_ATTRS }
        }
        section { id: "worldmap-methods", class: "dx-doc-section",
            h2 { class: "dx-h2", "WorldMapContext Methods" }
            PropsTable { rows: WORLD_MAP_METHODS }
        }
    }
}
