//! Modular 5-scenario interactive `WorldMap` documentation page (max 2 live mounts).

mod panels;
mod search;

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
    demo_custom_metadata, edge_status_markers, skewed_saas_arr, supply_chain_routes,
};
use crate::docs_components::DataAttrsTable;

use self::panels::{
    ContextLogBar, LinkedCountryChart, MarkerReadoutBar, RegionPresetBar, RouteSummaryBar,
};
use self::search::{CompareTable, SearchCompareBar, compare_arcs, compare_callouts};

/// Interactive `WorldMap` page covering all 5 flagship scenarios.
#[component]
pub fn ChartsWorldMapPage() -> Element {
    let scenario = use_signal(|| "search");
    let projection = use_signal(|| MapProjection::Globe);
    let renderer = use_signal(|| RendererMode::Svg);
    let scale_mode = use_signal(|| ChoroplethScale::Log);
    let status_filter = use_signal(|| None::<MarkerStatus>);
    let route_mode = use_signal(|| None::<RouteMode>);
    let route_animated = use_signal(|| false);
    let show_labels = use_signal(|| false);
    let wheel_zoom = use_signal(|| false);
    let compared =
        use_signal(|| vec!["Malaysia".to_owned(), "Singapore".to_owned(), "Indonesia".to_owned()]);
    let mut clicked_country = use_signal(|| None::<String>);
    let mut clicked_marker = use_signal(|| None::<MarkerClickEvent>);
    let mut context_event = use_signal(|| None::<MapContextMenuEvent>);
    let context_log = use_signal(|| "Right-click anywhere on the map in Regions mode".to_owned());
    let mut styled = use_signal(|| true);

    let active = *scenario.read();
    let is_flat = *projection.read() == MapProjection::Flat;
    let cur_renderer = *renderer.read();
    let is_styled = *styled.read();
    let cur_scale = *scale_mode.read();
    let cur_status = *status_filter.read();
    let cur_route = *route_mode.read();
    let flow_anim = *route_animated.read();
    let labels_on = *show_labels.read();
    let wz_on = *wheel_zoom.read();
    let compared_list = compared.read().clone();
    let (styled_code, headless_code) = world_map_snippets(active);

    let arr = skewed_saas_arr();
    let country_values =
        if active == "choropleth" || active == "search" { arr.clone() } else { HashMap::new() };
    let custom_metadata = if active == "search" || active == "choropleth" {
        demo_custom_metadata()
    } else {
        HashMap::new()
    };
    let pinned =
        if active == "search" { compare_callouts(&compared_list, &arr) } else { Vec::new() };
    let markers = if active == "markers" { edge_status_markers(cur_status) } else { Vec::new() };
    let routes = match active {
        "routes" => supply_chain_routes(cur_route, flow_anim),
        "search" => compare_arcs(&compared_list),
        _ => Vec::new(),
    };
    let linked_val =
        clicked_country.read().as_ref().and_then(|c| arr.get(c).copied()).unwrap_or(0.0);

    rsx! {
        section { id: "world-map-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Geospatial (5 flagship scenarios)",
                title: "177-Country 3D WorldMap",
                description: "Search & Compare with geodesic telemetry, SaaS Choropleth linked to a live Bar chart, proportional edge PoP markers with fly-to, weighted SLERP routes, and all 10 MapRegion presets (auto_rotate: false per WCAG 2.2.2).",
            }
        }
        section { id: "world-map-live", class: "dx-doc-section",
            PreviewWindow {
                title: "WorldMap Interactive Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(render_wm_toolbar(scenario, projection, renderer, active, is_flat, cur_renderer)),
                ScenarioControls { active, scale_mode, status_filter, route_mode, route_animated, show_labels, wheel_zoom }
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    world_map::Root {
                        initial_projection: MapProjection::Globe,
                        projection: Some(projection),
                        renderer: cur_renderer,
                        auto_rotate: false,
                        wheel_zoom: wz_on,
                        country_values,
                        custom_metadata,
                        choropleth_scale: cur_scale,
                        pinned_callouts: pinned,
                        markers: markers.clone(),
                        routes: routes.clone(),
                        show_country_labels: labels_on || active == "regions",
                        on_country_click: move |ev: CountryClickEvent| clicked_country.set(Some(ev.info.name)),
                        on_marker_click: move |ev: MarkerClickEvent| clicked_marker.set(Some(ev)),
                        on_context_menu: move |ev: MapContextMenuEvent| context_event.set(Some(ev)),
                        if active == "search" { SearchCompareBar { compared } }
                        if active == "regions" { RegionPresetBar {} }
                        world_map::Controls {}
                        world_map::Canvas {}
                        world_map::CountryCard { placement: InspectorPlacement::TopRight }
                        world_map::Legend {}
                        world_map::Tooltip {}
                        if active == "markers" { MarkerReadoutBar { markers, selected: clicked_marker } }
                        if active == "routes" { RouteSummaryBar { routes } }
                        if active == "regions" { ContextLogBar { menu_event: context_event, log_text: context_log } }
                    }
                    if active == "search" { CompareTable { names: compared_list, arr } }
                    if active == "choropleth" { LinkedCountryChart { country: clicked_country.read().clone(), arr_value: linked_val } }
                }
            }
        }
        WorldMapReferenceSections {}
    }
}

fn render_wm_toolbar(
    mut scenario: Signal<&'static str>,
    mut projection: Signal<MapProjection>,
    mut renderer: Signal<RendererMode>,
    active: &'static str,
    is_flat: bool,
    cur_renderer: RendererMode,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Scenario"),
            DemoControlButton { active: active == "search", on_click: move |()| scenario.set("search"), label: "Search & Compare" }
            DemoControlButton { active: active == "choropleth", on_click: move |()| scenario.set("choropleth"), label: "Choropleth" }
            DemoControlButton { active: active == "markers", on_click: move |()| scenario.set("markers"), label: "Markers" }
            DemoControlButton { active: active == "routes", on_click: move |()| scenario.set("routes"), label: "Routes" }
            DemoControlButton { active: active == "regions", on_click: move |()| scenario.set("regions"), label: "Regions" }
        }
        DemoControlGroup { label: Some("Projection"),
            DemoControlButton { active: !is_flat, on_click: move |()| projection.set(MapProjection::Globe), label: "3D Globe" }
            DemoControlButton { active: is_flat, on_click: move |()| projection.set(MapProjection::Flat), label: "2D Flat" }
        }
        DemoControlGroup { label: Some("Renderer"),
            DemoControlButton { active: cur_renderer == RendererMode::Svg, on_click: move |()| renderer.set(RendererMode::Svg), label: "SVG" }
            DemoControlButton { active: cur_renderer == RendererMode::Canvas, on_click: move |()| renderer.set(RendererMode::Canvas), label: "Canvas2D" }
        }
    }
}

#[component]
fn ScenarioControls(
    active: &'static str,
    mut scale_mode: Signal<ChoroplethScale>,
    mut status_filter: Signal<Option<MarkerStatus>>,
    mut route_mode: Signal<Option<RouteMode>>,
    mut route_animated: Signal<bool>,
    mut show_labels: Signal<bool>,
    mut wheel_zoom: Signal<bool>,
) -> Element {
    let cur_scale = *scale_mode.read();
    let cur_status = *status_filter.read();
    let cur_route = *route_mode.read();
    let anim = *route_animated.read();
    let labels = *show_labels.read();
    let wz = *wheel_zoom.read();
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
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if anim { "true" } else { "false" }, onclick: move |_| route_animated.set(!anim), "Directional Flow" }
            }
        } else if active == "regions" {
            div { class: "ak-wm-pill-row", role: "group", "aria-label": "Power user controls",
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if labels { "true" } else { "false" }, onclick: move |_| show_labels.set(!labels), "Country Labels" }
                button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if wz { "true" } else { "false" }, onclick: move |_| wheel_zoom.set(!wz), if wz { "Wheel Zoom: Direct" } else { "Wheel Zoom: Ctrl/Cmd" } }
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
