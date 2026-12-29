//! Reactive `WorldMapContext`, structured `HoveredMapTarget`, click & context-menu event payloads,
//! `InspectorPlacement`, camera helpers (including `fly_to`, `fly_to_region`, `fit_bounds`),
//! and `use_world_map()` hook.

mod types;

use std::collections::HashMap;
use std::rc::Rc;

use adoreka_charts_core::RendererMode;
use adoreka_charts_core::world_map::{
    ChoroplethScale, CountryInfo, CountryLabelConfig, MapCamera, MapMarker, MapProjection,
    MapRegion, MapRoute, MapTheme, PinnedCountryCallout, ProjectedWorldScene, country_geom_index,
    fit_bounds as core_fit_bounds, resolve_country_info,
};
use dioxus::prelude::*;

pub use types::{
    CountryClickEvent, HoveredMapTarget, InspectorPlacement, MapClickEvent, MapContextMenuEvent,
    MapContextTarget, MarkerClickEvent,
};
pub(crate) use types::{FlyToState, clamp_lat, clamp_zoom, wrap_lon};

/// Reactive state shared across `world_map::Root`, `Canvas`, `CountryCard`, `Controls`,
/// `Legend`, `Tooltip`, and custom user components via [`use_world_map`].
#[derive(Clone, Copy)]
#[non_exhaustive]
pub struct WorldMapContext {
    /// Deterministic instance ID used to scope SVG `<defs>` gradient IDs and ARIA links.
    pub surface_id: ReadSignal<String>,
    /// Active map projection (`MapProjection::Globe` or `MapProjection::Flat`).
    pub projection: Signal<MapProjection>,
    /// Requested rendering backend (`RendererMode::Svg` default; `Canvas` on `wasm32`).
    pub renderer: ReadSignal<RendererMode>,
    /// Active visual color theme (`MapTheme::AppleDark`, `AppleLight`, `Political`, `Atlas`, `Monochrome`).
    pub theme: Signal<MapTheme>,
    /// Active camera longitude, latitude, and zoom level.
    pub camera: Signal<MapCamera>,
    /// Whether hovering or keyboard-focusing regions updates the status tooltip.
    pub show_country_on_hover: Signal<bool>,
    /// Whether the 3D Globe continuously rotates when idle (paused while dragging; off by default per WCAG 2.2.2).
    pub auto_rotate: Signal<bool>,
    /// Whether plain mouse-wheel scrolling zooms the map (when `false`, requires Ctrl/Cmd + wheel).
    pub wheel_zoom: ReadSignal<bool>,
    /// Internal drag state used to pause auto-rotation during pointer drags.
    pub is_dragging: Signal<bool>,
    /// Reactive list of pinned countries rendered with collision-free callout arrows.
    pub pinned_callouts: ReadSignal<Vec<PinnedCountryCallout>>,
    /// Choropleth metric values keyed by Natural Earth country name.
    pub country_values: ReadSignal<HashMap<String, f64>>,
    /// Choropleth color scaling mode (`Linear`, `Log`, `Quantile`).
    pub choropleth_scale: ReadSignal<ChoroplethScale>,
    /// Whether zoom-aware progressive country labels are enabled.
    pub show_country_labels: ReadSignal<bool>,
    /// Configuration for progressive country label thresholds and caps.
    pub country_label_config: ReadSignal<CountryLabelConfig>,
    /// Extensible user-defined key-value metadata keyed by Natural Earth country name.
    pub custom_metadata: ReadSignal<HashMap<String, Vec<(String, String)>>>,
    /// Great-circle SLERP routes rendered on the map.
    pub routes: ReadSignal<Vec<MapRoute>>,
    /// Proportional markers / bubbles rendered on the map.
    pub markers: ReadSignal<Vec<MapMarker>>,
    /// Currently selected Natural Earth country name.
    pub selected_country: Signal<Option<String>>,
    /// Currently selected marker ID.
    pub selected_marker: Signal<Option<String>>,
    /// Last clicked map coordinate & nearest country (works on ocean clicks too).
    pub last_map_click: Signal<Option<MapClickEvent>>,
    /// Structured hovered or keyboard-focused map target.
    pub hovered_target: Signal<Option<HoveredMapTarget>>,
    /// Currently hovered or keyboard-selected country/region summary.
    pub hovered_region: Signal<Option<String>>,
    /// Viewport client coordinates `(x, y)` for cursor-following hover tooltips (`None` on keyboard focus).
    pub hover_client: Signal<Option<(f64, f64)>>,
    /// Optional callback fired when hover target changes.
    pub on_hover: Option<EventHandler<Option<HoveredMapTarget>>>,
    /// Optional callback fired when camera changes via user interaction or controls.
    pub on_camera_change: Option<EventHandler<MapCamera>>,
    /// Optional callback fired when projection toggles.
    pub on_projection_change: Option<EventHandler<MapProjection>>,
    /// Optional callback fired when a user clicks a country polygon.
    pub on_country_click: Option<EventHandler<CountryClickEvent>>,
    /// Optional callback fired when a user clicks anywhere on the map (land or ocean).
    pub on_map_click: Option<EventHandler<MapClickEvent>>,
    /// Optional callback fired when a user clicks a proportional marker.
    pub on_marker_click: Option<EventHandler<MarkerClickEvent>>,
    /// Optional callback fired when a user right-clicks the map surface.
    pub on_context_menu: Option<EventHandler<MapContextMenuEvent>>,
    /// Internal flag preventing document theme syncing from overwriting a manual theme choice.
    pub(crate) theme_user_overridden: Signal<bool>,
    /// Internal active camera fly-to transition state.
    pub(crate) fly_to_state: Signal<Option<FlyToState>>,
    /// Memoized, reference-counted projected world scene (`O(1)` clone on hot paths).
    pub scene: Memo<Rc<ProjectedWorldScene>>,
    /// Logical SVG viewport width.
    pub width: ReadSignal<f64>,
    /// Logical SVG viewport height.
    pub height: ReadSignal<f64>,
}

impl WorldMapContext {
    /// Returns the DOM ID for the optional HTML5 `<canvas>` backing element.
    pub fn canvas_element_id(&self) -> String {
        format!("dx-map-canvas-{}", self.surface_id.read())
    }

    /// Resolves the active `WorldMap` renderer (`"canvas"` on `wasm32` when
    /// `RendererMode::Canvas` is requested; `"svg"` everywhere else including SSR/Blitz).
    pub fn active_renderer(&self) -> &'static str {
        #[cfg(target_arch = "wasm32")]
        {
            if *self.renderer.read() == RendererMode::Canvas { "canvas" } else { "svg" }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = &self.renderer;
            "svg"
        }
    }

    /// Updates `camera` and notifies `on_camera_change`.
    pub fn set_camera(&mut self, cam: MapCamera) {
        self.camera.set(cam);
        if let Some(cb) = self.on_camera_change {
            cb.call(cam);
        }
    }

    /// Cancels any active smooth camera fly-to transition immediately.
    pub fn cancel_fly_to(&mut self) {
        if self.fly_to_state.peek().is_some() {
            self.fly_to_state.set(None);
        }
    }

    /// Smoothly flies the camera to `target` (respects `prefers-reduced-motion` and cancels
    /// automatically if the user starts dragging or wheel-zooming). On non-WASM targets,
    /// updates the camera immediately.
    pub fn fly_to(&mut self, target: MapCamera) {
        let sanitized = MapCamera {
            lon: if target.lon.is_finite() { wrap_lon(target.lon) } else { 0.0 },
            lat: if target.lat.is_finite() { clamp_lat(target.lat) } else { 0.0 },
            zoom: if target.zoom.is_finite() { clamp_zoom(target.zoom) } else { 1.0 },
        };
        self.auto_rotate.set(false);
        #[cfg(target_arch = "wasm32")]
        {
            let from = *self.camera.peek();
            self.fly_to_state.set(Some(FlyToState { from, to: sanitized, duration_ms: 450.0 }));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.cancel_fly_to();
            self.set_camera(sanitized);
        }
    }

    /// Smoothly flies the camera to a built-in [`MapRegion`] preset for the active projection.
    pub fn fly_to_region(&mut self, region: MapRegion) {
        let proj = *self.projection.peek();
        let w = *self.width.peek();
        let h = *self.height.peek();
        let cam = region.camera(proj, w, h);
        self.fly_to(cam);
    }

    /// Computes a bounding-box camera via [`adoreka_charts_core::world_map::fit_bounds`] and
    /// smoothly flies to it. Safely handles antimeridian-crossing or invalid bounds.
    pub fn fit_bounds(&mut self, min_lon: f64, max_lon: f64, min_lat: f64, max_lat: f64) {
        let proj = *self.projection.peek();
        let w = *self.width.peek();
        let h = *self.height.peek();
        let cam = core_fit_bounds(min_lon, max_lon, min_lat, max_lat, proj, w, h);
        self.fly_to(cam);
    }

    /// Updates `projection` (with default camera framing) and notifies `on_projection_change`.
    pub fn set_projection(&mut self, proj: MapProjection) {
        self.cancel_fly_to();
        self.projection.set(proj);
        let cam = resolve_initial_camera(proj, MapCamera::default());
        self.set_camera(cam);
        if let Some(cb) = self.on_projection_change {
            cb.call(proj);
        }
    }

    /// Updates both formatted `hovered_region` and structured `hovered_target`, notifying `on_hover`.
    pub fn set_hovered(
        &mut self,
        target: Option<HoveredMapTarget>,
        label: Option<String>,
        client: Option<(f64, f64)>,
    ) {
        let target_changed = *self.hovered_target.peek() != target;
        if target_changed {
            self.hovered_target.set(target.clone());
            self.hovered_region.set(label);
            if let Some(cb) = self.on_hover {
                cb.call(target);
            }
        }
        if *self.hover_client.peek() != client {
            self.hover_client.set(client);
        }
    }

    /// Clears hover state when active.
    pub fn clear_hover(&mut self) {
        if self.hovered_target.peek().is_some()
            || self.hovered_region.peek().is_some()
            || self.hover_client.peek().is_some()
        {
            self.set_hovered(None, None, None);
        }
    }

    /// Resolves full static + extensible [`CountryInfo`] for any Natural Earth country name.
    #[must_use]
    pub fn country_info(&self, name: &str) -> Option<CountryInfo> {
        let metric = lookup_country_metric(&self.country_values.read(), name);
        let custom = self.custom_metadata.read().get(name).cloned().unwrap_or_default();
        resolve_country_info(name, metric, custom)
    }

    /// Non-subscribing variant of [`Self::country_info`] for event handlers.
    #[must_use]
    pub(crate) fn country_info_peek(&self, name: &str) -> Option<CountryInfo> {
        let metric = lookup_country_metric(&self.country_values.peek(), name);
        let custom = self.custom_metadata.peek().get(name).cloned().unwrap_or_default();
        resolve_country_info(name, metric, custom)
    }

    /// Returns the full [`CountryInfo`] for the currently selected country, if any.
    #[must_use]
    pub fn selected_info(&self) -> Option<CountryInfo> {
        let name = self.selected_country.read().clone()?;
        self.country_info(&name)
    }

    /// Programmatically selects a country by Natural Earth name.
    pub fn select_country(&mut self, name: impl Into<String>) {
        self.selected_country.set(Some(name.into()));
    }

    /// Programmatically selects a marker by ID.
    pub fn select_marker(&mut self, id: impl Into<String>) {
        self.selected_marker.set(Some(id.into()));
    }

    /// Clears the active country selection, marker selection, and last click point.
    pub fn clear_selection(&mut self) {
        self.selected_country.set(None);
        self.selected_marker.set(None);
        self.last_map_click.set(None);
    }

    /// Cycles through the built-in [`MapTheme`] presets and locks against `auto_follow` overrides.
    pub fn cycle_theme(&mut self) {
        let next = self.theme.peek().next();
        self.theme_user_overridden.set(true);
        self.theme.set(next);
    }

    /// Centers/rotates the map camera onto a geographic coordinate `(lon, lat)`
    /// and pauses auto-rotation so the focused country stays centered.
    pub fn focus_country(&mut self, lon: f64, lat: f64) {
        if !lon.is_finite() || !lat.is_finite() {
            return;
        }
        self.cancel_fly_to();
        self.auto_rotate.set(false);
        let mut cam = *self.camera.peek();
        cam.lon = wrap_lon(lon);
        cam.lat = clamp_lat(lat);
        self.set_camera(cam);
    }

    /// Adjusts camera zoom by a multiplicative factor, clamped safely to `[0.6, 5.0]`.
    pub fn zoom_by(&mut self, factor: f64) {
        if !factor.is_finite() || factor <= 0.0 {
            return;
        }
        self.cancel_fly_to();
        let mut cam = *self.camera.peek();
        let cur = if cam.zoom.is_finite() { cam.zoom } else { 1.0 };
        cam.zoom = clamp_zoom(cur * factor);
        self.set_camera(cam);
    }

    /// Resets the camera to the default framing for the active projection.
    pub fn reset_view(&mut self) {
        self.cancel_fly_to();
        let proj = *self.projection.peek();
        self.set_camera(resolve_initial_camera(proj, MapCamera::default()));
    }
}

/// Escape-hatch hook to read or control the nearest ancestor `world_map::Root`.
pub fn use_world_map() -> WorldMapContext {
    use_context::<WorldMapContext>()
}

fn lookup_country_metric(map: &HashMap<String, f64>, name: &str) -> Option<f64> {
    if let Some(&v) = map.get(name) {
        return Some(v);
    }
    let idx = country_geom_index(name)?;
    map.iter().find_map(|(k, &v)| (country_geom_index(k) == Some(idx)).then_some(v))
}

pub(crate) fn resolve_initial_camera(
    initial_projection: MapProjection,
    initial_camera: MapCamera,
) -> MapCamera {
    if initial_projection == MapProjection::Flat && initial_camera == MapCamera::default() {
        MapCamera { lon: 5.0, lat: 12.0, zoom: 1.0 }
    } else {
        initial_camera
    }
}

#[cfg(test)]
// Tests assert exact literal camera coordinates returned by resolve_initial_camera.
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_default_camera_override() {
        let flat = resolve_initial_camera(MapProjection::Flat, MapCamera::default());
        assert_eq!(flat.lon, 5.0);
        assert_eq!(flat.lat, 12.0);
        assert_eq!(flat.zoom, 1.0);
        let globe = resolve_initial_camera(MapProjection::Globe, MapCamera::default());
        assert_eq!(globe, MapCamera::default());
    }
}
