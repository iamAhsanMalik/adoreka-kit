//! Source-grounded API reference tables for `world_map::*` and `SyncGroup` hooks.

use dx_docs_kit::prelude::{PartRow, PropRow};

use super::DataAttrRow;

/// Compound anatomy diagram for `world_map::*`.
pub const WORLD_MAP_ANATOMY: &str = r"world_map::Root {           // Owns projection, camera, fly-to, choropleth, markers & routes
    world_map::Controls {}  // Optional headless toolbar (projection, theme, zoom, reset)
    world_map::Canvas {}    // Delegated SVG surface: countries, labels, routes, markers & callouts
    world_map::CountryCard {} // Optional floating/inline country metadata inspector
    world_map::Legend {}    // Choropleth scale bands (Linear/Log/Quantile) or continent swatches
    world_map::Tooltip {}   // Cursor/pinned tooltip + polite screen-reader live region
}";

/// Compound component parts under `world_map::*`.
pub const WORLD_MAP_PARTS: &[PartRow] = &[
    PartRow {
        name: "world_map::Root",
        role: "<div data-world-map>",
        desc: "Owns projection, camera (lon/lat/zoom), MapTheme, selection, drag state, opt-in auto-rotate, routes, choropleth values, and pinned callouts.",
    },
    PartRow {
        name: "world_map::Controls",
        role: "<div data-world-map-controls>",
        desc: "Drop-in headless toolbar for Flat/Globe toggle, MapTheme cycling, Auto-rotate toggle, +/- zoom, and Reset view.",
    },
    PartRow {
        name: "world_map::Canvas",
        role: "<svg role=\"img\" tabindex=\"0\">",
        desc: "Renders 177 Natural Earth countries in Equirectangular Flat or 3D Orthographic Globe with hemisphere culling, choropleth shading, and SLERP routes.",
    },
    PartRow {
        name: "world_map::CountryCard",
        role: "<aside data-world-map-card>",
        desc: "Floating or inline country inspector showing clicked country metadata, choropleth metric, and custom key-value rows.",
    },
    PartRow {
        name: "world_map::Legend",
        role: "<div data-world-map-legend>",
        desc: "Displays choropleth scale bands (Linear, Log, or Quantile) when country_values are active, or continent swatches otherwise.",
    },
    PartRow {
        name: "world_map::Tooltip",
        role: "status / aria-live=polite",
        desc: "Displays hovered country, marker, route, or keyboard-focused pinned callout metrics; clears cleanly on ocean leave.",
    },
];

/// Props reference for `world_map::Root`.
pub const WORLD_MAP_ROOT_PROPS: &[PropRow] = &[
    PropRow {
        name: "initial_projection / projection",
        ty: "MapProjection / Option<Signal<MapProjection>>",
        default: "MapProjection::Flat",
        desc: "Uncontrolled or controlled projection: MapProjection::Flat or MapProjection::Globe.",
    },
    PropRow {
        name: "initial_theme / theme",
        ty: "MapTheme / Option<Signal<MapTheme>>",
        default: "MapTheme::AppleDark",
        desc: "Built-in themes: AppleDark, AppleLight, Political, Atlas, and Monochrome.",
    },
    PropRow {
        name: "initial_camera / camera",
        ty: "MapCamera / Option<Signal<MapCamera>>",
        default: "Auto",
        desc: "Optional starting or controlled { lon, lat, zoom } camera coordinates.",
    },
    PropRow {
        name: "country_values",
        ty: "ReadSignal<HashMap<String, f64>>",
        default: "HashMap::new()",
        desc: "Choropleth data map keyed by Natural Earth country name (case-insensitive lookup).",
    },
    PropRow {
        name: "custom_metadata",
        ty: "ReadSignal<HashMap<String, Vec<(String, String)>>>",
        default: "HashMap::new()",
        desc: "Per-country custom key-value rows rendered inside world_map::CountryCard.",
    },
    PropRow {
        name: "routes",
        ty: "ReadSignal<Vec<MapRoute>>",
        default: "vec![]",
        desc: "Great-circle geodesic arcs (from_lon/lat -> to_lon/lat) rendered with spherical interpolation.",
    },
    PropRow {
        name: "pinned_callouts",
        ty: "ReadSignal<Vec<PinnedCountryCallout>>",
        default: "vec![]",
        desc: "Callout cards with collision-avoiding leader arrows pinned to country lon/lat.",
    },
    PropRow {
        name: "show_country_on_hover / wheel_zoom",
        ty: "bool / bool",
        default: "true / false",
        desc: "Controls hover tooltip inspection and plain scroll-wheel zoom behavior.",
    },
    PropRow {
        name: "auto_rotate",
        ty: "bool",
        default: "false",
        desc: "Opt-in 3D Globe rotation (off by default per WCAG 2.2.2; pauses on drag and reduced motion).",
    },
    PropRow {
        name: "choropleth_scale",
        ty: "ReadSignal<ChoroplethScale>",
        default: "ChoroplethScale::Linear",
        desc: "Choropleth normalization mode: Linear, Log (guards <= 0 / NaN), or Quantile.",
    },
    PropRow {
        name: "markers",
        ty: "ReadSignal<Vec<MapMarker>>",
        default: "vec![]",
        desc: "Proportional point markers at (lon, lat) with Healthy/Degraded/Outage status and pulse rings.",
    },
    PropRow {
        name: "show_country_labels / country_label_config",
        ty: "ReadSignal<bool> / ReadSignal<CountryLabelConfig>",
        default: "false / Default",
        desc: "Zoom-aware progressive country labels with collision avoidance and Globe limb culling.",
    },
    PropRow {
        name: "on_country_click / on_marker_click / on_map_click / on_context_menu / on_hover",
        ty: "Option<EventHandler<...>>",
        default: "None",
        desc: "Interactive callbacks for country/marker/ocean clicks, hover targets, and headless context menu.",
    },
    PropRow {
        name: "renderer",
        ty: "ReadSignal<RendererMode>",
        default: "RendererMode::Svg",
        desc: "Selects SVG or optional HTML5 Canvas2D backend on wasm32 (skips 177-country SVG VDOM in Canvas2D mode).",
    },
    PropRow {
        name: "width / height",
        ty: "f64",
        default: "880.0 / 410.0",
        desc: "SVG viewBox dimensions for the map canvas.",
    },
];

/// Semantic `data-*` attributes emitted by `world_map::*`.
pub const WORLD_MAP_DATA_ATTRS: &[DataAttrRow] = &[
    DataAttrRow {
        attr: "data-world-map",
        values: "data-hover-enabled=\"true|false\"",
        target: "world_map::Root",
        desc: "Root container hook reflecting whether hover region readouts are enabled.",
    },
    DataAttrRow {
        attr: "data-world-map-land",
        values: "child path[data-part=\"country\"]",
        target: "world_map::Canvas (<g>)",
        desc: "Targets projected country landmass polygons (177 Natural Earth countries).",
    },
    DataAttrRow {
        attr: "data-world-map-callout",
        values: "ISO code (e.g. \"MY\", \"PK\", \"US\")",
        target: "world_map::Canvas (<g>)",
        desc: "Targets individual pinned country callout badges and leader lines.",
    },
    DataAttrRow {
        attr: "data-world-map-markers",
        values: "child circle[data-part=\"marker\"][data-status]",
        target: "world_map::Canvas (<g>)",
        desc: "Targets proportional marker bubbles and optional [data-part=\"marker-pulse\"] rings.",
    },
    DataAttrRow {
        attr: "data-world-map-labels",
        values: "child text[data-part=\"country-label\"][data-tier]",
        target: "world_map::Canvas (<g>)",
        desc: "Targets zoom-aware progressive country labels (tier 0 major, 1 medium, 2 small).",
    },
    DataAttrRow {
        attr: "data-map-legend-scale",
        values: "\"linear\" | \"log\" | \"quantile\"",
        target: "world_map::Legend",
        desc: "Exposed on world_map::Legend when choropleth scale bands are active.",
    },
    DataAttrRow {
        attr: "data-world-map-tooltip",
        values: "data-active=\"true|false\"",
        target: "world_map::Tooltip",
        desc: "Live-region readout active while hovering a country, marker, route, or callout.",
    },
];

/// Methods available on `WorldMapContext` returned by `use_world_map()`.
pub const WORLD_MAP_METHODS: &[PropRow] = &[
    PropRow {
        name: "map.focus_country(lon, lat)",
        ty: "fn(&mut self, f64, f64)",
        default: "—",
        desc: "Centers camera on target country coordinate and pauses auto-rotate.",
    },
    PropRow {
        name: "map.zoom_by(factor)",
        ty: "fn(&mut self, f64)",
        default: "—",
        desc: "Multiplies camera zoom clamped safely to [0.6, 5.0].",
    },
    PropRow {
        name: "map.fly_to(camera) / map.fly_to_region(region)",
        ty: "fn(&mut self, MapCamera / MapRegion)",
        default: "—",
        desc: "Smoothly animates camera to target or built-in MapRegion preset (respects reduced motion).",
    },
    PropRow {
        name: "map.fit_bounds(min_lon, max_lon, min_lat, max_lat)",
        ty: "fn(&mut self, f64, f64, f64, f64)",
        default: "—",
        desc: "Computes bounding-box framing (antimeridian-safe) and smoothly flies the camera to fit.",
    },
    PropRow {
        name: "map.reset_view()",
        ty: "fn(&mut self)",
        default: "—",
        desc: "Restores default projection camera for Flat or 3D Globe.",
    },
    PropRow {
        name: "map.projection / map.auto_rotate",
        ty: "Signal<MapProjection> / Signal<bool>",
        default: "—",
        desc: "Reactive signals to switch Flat/Globe or toggle 3D auto-rotation.",
    },
];

/// Context hooks and export helpers documented on the `SyncGroup` API page.
pub const HOOKS_ROWS: &[PartRow] = &[
    PartRow {
        name: "use_chart() -> ChartContext",
        role: "Inside chart::Root",
        desc: "Accesses Memo<Rc<SceneIr>>, hover_state, selected_bucket, brush_range, hidden_series, toggle_series(), and reset_zoom().",
    },
    PartRow {
        name: "export_scene_to_png_data_url / export_scene_to_csv",
        role: "adoreka_kit::charts",
        desc: "Pure-Rust offscreen HiDPI PNG export and RFC 4180 CSV data export.",
    },
    PartRow {
        name: "use_world_map() -> WorldMapContext",
        role: "Inside world_map::Root",
        desc: "Accesses camera, projection, auto_rotate, hovered_region, focus_country(), zoom_by(), and reset_view().",
    },
    PartRow {
        name: "try_use_context::<ChartSyncContext>()",
        role: "Inside chart::SyncGroup",
        desc: "Reads or updates shared active_label across synchronized sibling charts.",
    },
];
