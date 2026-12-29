//! Compiled [`ProjectedWorldScene`] builder, choropleth normalization, route projection,
//! and collision-avoiding callout & progressive country label layout.

mod choropleth;
mod layout;
mod project;
mod types;

#[cfg(test)]
mod tests;

use std::collections::HashMap;

use crate::world_map::geodesy::MapRoute;
use crate::world_map::projection::{MapCamera, MapProjection, ProjectionFrame};

use choropleth::compute_choropleth_scale;
use layout::layout_country_labels;
pub use layout::{layout_callouts, short_country_label};
use project::{
    build_graticule, project_countries, project_markers, project_routes, resolve_country_values,
};
pub use types::{
    ChoroplethScale, ChoroplethTone, CountryLabelConfig, MapMarker, MarkerStatus,
    PinnedCountryCallout, PlacedCallout, PlacedCountryLabel, ProjectedCountry, ProjectedMarker,
    ProjectedRoute, ProjectedWorldScene, WorldMapConfig,
};

/// Compiles the full 177-country Natural Earth scene, graticule, SLERP routes, choropleth
/// intensities, and collision-free callouts into a single cacheable [`ProjectedWorldScene`].
// Public API preserves `&HashMap<String, f64>` for ergonomic caller construction.
#[allow(clippy::implicit_hasher)]
#[must_use]
pub fn build_world_map_scene(
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
    country_values: &HashMap<String, f64>,
    routes: &[MapRoute],
    pinned_callouts: &[PinnedCountryCallout],
) -> ProjectedWorldScene {
    build_world_map_scene_with_config(
        projection,
        cam,
        width,
        height,
        country_values,
        routes,
        pinned_callouts,
        WorldMapConfig::default(),
    )
}

/// Compiles the full 177-country Natural Earth scene using explicit [`WorldMapConfig`] bounds.
// Internal/public builder preserving explicit coordinate params and `&HashMap<String, f64>`.
#[allow(clippy::too_many_arguments, clippy::implicit_hasher)]
#[must_use]
pub fn build_world_map_scene_with_config(
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
    country_values: &HashMap<String, f64>,
    routes: &[MapRoute],
    pinned_callouts: &[PinnedCountryCallout],
    config: WorldMapConfig,
) -> ProjectedWorldScene {
    build_world_map_scene_full(
        projection,
        cam,
        width,
        height,
        country_values,
        routes,
        &[],
        pinned_callouts,
        config,
    )
}

/// Compiles the full 177-country Natural Earth scene including proportional [`MapMarker`] bubbles,
/// choropleth scaling, weighted/animated SLERP routes, collision-free callouts, and optional
/// zoom-aware progressive country labels.
// Internal/public builder preserving explicit coordinate params and `&HashMap<String, f64>`.
#[allow(clippy::too_many_arguments, clippy::implicit_hasher)]
#[must_use]
pub fn build_world_map_scene_full(
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
    country_values: &HashMap<String, f64>,
    routes: &[MapRoute],
    markers: &[MapMarker],
    pinned_callouts: &[PinnedCountryCallout],
    config: WorldMapConfig,
) -> ProjectedWorldScene {
    let config = config.sanitized();
    let w = if width.is_finite() {
        width.clamp(config.min_width, config.max_dimension)
    } else {
        config.fallback_width
    };
    let h = if height.is_finite() {
        height.clamp(config.min_height, config.max_dimension)
    } else {
        config.fallback_height
    };
    let cam = MapCamera {
        lon: if cam.lon.is_finite() { cam.lon } else { 0.0 },
        lat: if cam.lat.is_finite() { cam.lat } else { 0.0 },
        zoom: if cam.zoom.is_finite() { cam.zoom.clamp(0.5, 12.0) } else { 1.0 },
    };
    let frame = ProjectionFrame::new(projection, cam, w, h);
    let globe_radius = frame.r;

    let graticule = build_graticule(&frame);
    let country_val_by_idx = resolve_country_values(country_values);
    let (intensities, tones, choropleth_breaks, choropleth_diverging) =
        compute_choropleth_scale(&country_val_by_idx, config.choropleth_scale);

    let countries = project_countries(&frame, &country_val_by_idx, &intensities, &tones);
    let projected_routes = project_routes(&frame, routes, config.route_steps);
    let projected_markers = project_markers(&frame, markers);
    let callouts = layout_callouts(pinned_callouts, projection, cam, w, h);
    let country_labels = if config.show_country_labels {
        layout_country_labels(&countries, &callouts, &frame, config.country_label_config)
    } else {
        Vec::new()
    };

    ProjectedWorldScene {
        width: w,
        height: h,
        projection,
        globe_radius,
        graticule,
        countries,
        routes: projected_routes,
        markers: projected_markers,
        callouts,
        country_labels,
        choropleth_scale: config.choropleth_scale,
        choropleth_breaks,
        choropleth_diverging,
    }
}
