//! Compiled, projected world map scene-IR records.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::world_map::geodesy::RouteMode;
use crate::world_map::meta::Continent;
use crate::world_map::projection::{MapProjection, ProjectedPoint};

use super::{ChoroplethScale, ChoroplethTone, MarkerStatus};

/// Data-driven country callout pinned by user search/filter (e.g. Malaysia, Pakistan, India, US).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PinnedCountryCallout {
    /// Configured `name` value (name).
    pub name: String,
    /// Configured `code` value (code).
    pub code: String,
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `primary_metric` value (primary metric).
    pub primary_metric: String,
    /// Configured `secondary_metric` value (secondary metric).
    pub secondary_metric: Option<String>,
    /// Configured `color` value (color).
    pub color: Option<String>,
}

/// Compiled SVG path, static region/ISO tags, and choropleth metadata for one Natural Earth country.
///
/// Only derives `Serialize` (not `Deserialize`) under the `serde` feature because `name` and
/// `iso2` borrow static slices.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct ProjectedCountry {
    /// Configured `index` value (index).
    pub index: usize,
    /// Configured `name` value (name).
    pub name: &'static str,
    /// Configured `iso2` value (iso2).
    pub iso2: &'static str,
    /// Configured `continent` value (continent).
    pub continent: Continent,
    /// Configured `d` value (d).
    pub d: String,
    /// Configured `centroid_x` value (centroid x).
    pub centroid_x: f64,
    /// Configured `centroid_y` value (centroid y).
    pub centroid_y: f64,
    /// Configured `centroid_visible` value (centroid visible).
    pub centroid_visible: bool,
    /// Configured `value` value (value).
    pub value: Option<f64>,
    /// Normalized choropleth intensity in `[0.0, 1.0]` (magnitude relative to scale).
    pub intensity: f64,
    /// Semantic sign classification preventing `<= 0.0` values from rendering as positive indigo.
    pub tone: ChoroplethTone,
}

impl ProjectedCountry {
    /// Default choropleth CSS fill color for this country, or `None` when unvalued.
    #[must_use]
    pub const fn choropleth_color(&self) -> Option<&'static str> {
        self.tone.default_color()
    }

    /// Recommended fill opacity for this country's choropleth overlay (`1.0` when unvalued).
    #[must_use]
    pub fn choropleth_opacity(&self) -> f64 {
        match self.tone {
            ChoroplethTone::None => 1.0,
            ChoroplethTone::Neutral => 0.28,
            ChoroplethTone::Negative if self.intensity <= 0.0 => 0.28,
            ChoroplethTone::Negative | ChoroplethTone::Positive => 0.36 + self.intensity * 0.60,
        }
    }
}

/// Compiled great-circle SVG arc and geodesic metrics for one [`crate::world_map::MapRoute`].
///
/// Only derives `Serialize` (not `Deserialize`) under the `serde` feature because `compass`
/// borrows a static string slice.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct ProjectedRoute {
    /// Configured `id` value (id).
    pub id: String,
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `d` value (d).
    pub d: String,
    /// Configured `start` value (start).
    pub start: ProjectedPoint,
    /// Configured `end` value (end).
    pub end: ProjectedPoint,
    /// Configured `color` value (color).
    pub color: String,
    /// Configured `mode` value (mode).
    pub mode: RouteMode,
    /// Configured `distance_km` value (distance km).
    pub distance_km: f64,
    /// Configured `bearing_deg` value (bearing deg).
    pub bearing_deg: f64,
    /// Configured `compass` value (compass).
    pub compass: &'static str,
    /// Configured `transit_hours` value (transit hours).
    pub transit_hours: f64,
    /// Optional raw positive weight supplied on the source [`crate::world_map::MapRoute`].
    pub weight: Option<f64>,
    /// Computed SVG stroke width clamped to `[1.2, 5.0]` (defaults to `1.8` when unweighted).
    pub stroke_width: f64,
    /// Whether directional arc dash animation is enabled.
    pub animated: bool,
}

/// Projected 2D marker bubble ready for delegated `<svg>` rendering and hit-testing.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ProjectedMarker {
    /// Configured `id` value (id).
    pub id: String,
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `x` value (x).
    pub x: f64,
    /// Configured `y` value (y).
    pub y: f64,
    /// Configured `radius` value (radius).
    pub radius: f64,
    /// Configured `value` value (value).
    pub value: Option<f64>,
    /// Configured `color` value (color).
    pub color: String,
    /// Configured `status` value (status).
    pub status: Option<MarkerStatus>,
    /// Configured `pulse` value (pulse).
    pub pulse: bool,
}

/// Collision-resolved, zoom-gated country label placed directly on the map canvas.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct PlacedCountryLabel {
    /// Configured `name` value (name).
    pub name: &'static str,
    /// Configured `display_name` value (display name).
    pub display_name: &'static str,
    /// Configured `iso2` value (iso2).
    pub iso2: &'static str,
    /// Configured `x` value (x).
    pub x: f64,
    /// Configured `y` value (y).
    pub y: f64,
    /// Configured `tier` value (tier).
    pub tier: u8,
}

/// Collision-resolved leader-line callout geometry.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PlacedCallout {
    /// Configured `code` value (code).
    pub code: String,
    /// Configured `name` value (name).
    pub name: String,
    /// Configured `primary_metric` value (primary metric).
    pub primary_metric: String,
    /// Configured `secondary_metric` value (secondary metric).
    pub secondary_metric: Option<String>,
    /// Configured `color` value (color).
    pub color: String,
    /// Configured `px` value (px).
    pub px: f64,
    /// Configured `py` value (py).
    pub py: f64,
    /// Configured `bx` value (bx).
    pub bx: f64,
    /// Configured `by` value (by).
    pub by: f64,
    /// Configured `tx` value (tx).
    pub tx: f64,
    /// Configured `ty` value (ty).
    pub ty: f64,
    /// Configured `box_w` value (box w).
    pub box_w: f64,
    /// Configured `box_h` value (box h).
    pub box_h: f64,
}

/// Complete compiled `WorldMap` scene cached in `Memo<Rc<ProjectedWorldScene>>` so pointer
/// hovering never re-projects any of the 177 Natural Earth countries.
///
/// Only derives `Serialize` (not `Deserialize`) under the `serde` feature because contained
/// [`ProjectedCountry`] and [`ProjectedRoute`] items borrow static string slices.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct ProjectedWorldScene {
    /// Configured `width` value (width).
    pub width: f64,
    /// Configured `height` value (height).
    pub height: f64,
    /// Configured `projection` value (projection).
    pub projection: MapProjection,
    /// Configured `globe_radius` value (globe radius).
    pub globe_radius: f64,
    /// Configured `graticule` value (graticule).
    pub graticule: Vec<String>,
    /// Configured `countries` value (countries).
    pub countries: Vec<ProjectedCountry>,
    /// Configured `routes` value (routes).
    pub routes: Vec<ProjectedRoute>,
    /// Configured `markers` value (markers).
    pub markers: Vec<ProjectedMarker>,
    /// Configured `callouts` value (callouts).
    pub callouts: Vec<PlacedCallout>,
    /// Configured `country_labels` value (country labels).
    pub country_labels: Vec<PlacedCountryLabel>,
    /// Configured `choropleth_scale` value (choropleth scale).
    pub choropleth_scale: ChoroplethScale,
    /// Representative scale band stops (up to 5 sorted values) for legend rendering.
    pub choropleth_breaks: Vec<f64>,
    /// Whether the active choropleth scale spans diverging negative/neutral/positive values.
    pub choropleth_diverging: bool,
}
