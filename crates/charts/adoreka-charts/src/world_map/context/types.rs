//! Structured event payloads, hover targets, camera clamps, and inspector placement types for `world_map`.

use adoreka_charts_core::world_map::{CountryInfo, MapCamera, MarkerStatus};

pub(crate) const MAP_MIN_ZOOM: f64 = 0.6;
pub(crate) const MAP_MAX_ZOOM: f64 = 5.0;
pub(crate) const MAP_MIN_LAT: f64 = -75.0;
pub(crate) const MAP_MAX_LAT: f64 = 75.0;

#[inline]
pub(crate) fn wrap_lon(lon: f64) -> f64 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

#[inline]
pub(crate) fn clamp_lat(lat: f64) -> f64 {
    lat.clamp(MAP_MIN_LAT, MAP_MAX_LAT)
}

#[inline]
pub(crate) fn clamp_zoom(zoom: f64) -> f64 {
    zoom.clamp(MAP_MIN_ZOOM, MAP_MAX_ZOOM)
}

/// Structured target describing what the user is currently hovering or focusing on the map.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum HoveredMapTarget {
    /// A Natural Earth country polygon.
    Country {
        /// Country display name.
        name: String,
        /// ISO 3166-1 alpha-2 country code.
        iso2: String,
        /// Optional choropleth metric value.
        value: Option<f64>,
    },
    /// A great-circle SLERP route.
    Route {
        /// Unique route identifier.
        id: String,
        /// Route display label.
        label: String,
        /// Great-circle route distance in kilometers.
        distance_km: f64,
    },
    /// A pinned country callout marker.
    Callout {
        /// Country or callout display name.
        name: String,
        /// Short country or region code.
        code: String,
        /// Primary formatted metric text.
        primary_metric: String,
    },
    /// A proportional map marker / bubble.
    Marker {
        /// Unique marker identifier.
        id: String,
        /// Marker display label.
        label: String,
        /// Optional numeric metric value.
        value: Option<f64>,
        /// Optional semantic marker status.
        status: Option<MarkerStatus>,
    },
}

/// Event payload emitted when a user clicks any of the 177 countries on `world_map::Canvas`.
#[derive(Debug, Clone, PartialEq)]
pub struct CountryClickEvent {
    /// Configured `info` value (info).
    pub info: CountryInfo,
    /// Configured `client_x` value (client x).
    pub client_x: f64,
    /// Configured `client_y` value (client y).
    pub client_y: f64,
}

/// Event payload emitted when a user clicks anywhere on the map surface (land or ocean).
#[derive(Debug, Clone, PartialEq)]
pub struct MapClickEvent {
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `country` value (country).
    pub country: Option<CountryInfo>,
    /// Configured `nearest_country` value (nearest country).
    pub nearest_country: Option<(String, f64)>,
}

/// Event payload emitted when a user clicks a proportional [`adoreka_charts_core::world_map::MapMarker`] on `world_map::Canvas`.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerClickEvent {
    /// Configured `id` value (id).
    pub id: String,
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `value` value (value).
    pub value: Option<f64>,
    /// Configured `status` value (status).
    pub status: Option<MarkerStatus>,
    /// Configured `client_x` value (client x).
    pub client_x: f64,
    /// Configured `client_y` value (client y).
    pub client_y: f64,
}

/// Target under the pointer when a right-click (`contextmenu`) event fires on `world_map::Canvas`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MapContextTarget {
    /// A Natural Earth country polygon.
    Country {
        /// Country display name.
        name: String,
        /// Optional choropleth metric value.
        value: Option<f64>,
    },
    /// A great-circle route arc or endpoint.
    Route {
        /// Unique route identifier.
        id: String,
        /// Route display label.
        label: String,
    },
    /// A proportional marker / bubble.
    Marker {
        /// Unique marker identifier.
        id: String,
        /// Marker display label.
        label: String,
    },
    /// Open water / unmapped ocean area.
    Ocean,
}

/// Event payload emitted when a user right-clicks `world_map::Canvas` and `on_context_menu` is set.
#[derive(Debug, Clone, PartialEq)]
pub struct MapContextMenuEvent {
    /// Configured `client_x` value (client x).
    pub client_x: f64,
    /// Configured `client_y` value (client y).
    pub client_y: f64,
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `target` value (target).
    pub target: MapContextTarget,
}

/// Internal camera fly-to animation request.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FlyToState {
    pub from: MapCamera,
    pub to: MapCamera,
    pub duration_ms: f64,
}

/// Placement mode for the headless `world_map::CountryCard` inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorPlacement {
    /// Floating card anchored top-right inside the map container.
    #[default]
    TopRight,
    /// Floating card anchored bottom-left inside the map container.
    BottomLeft,
    /// Inline block rendered in normal document flow wherever the user places it.
    Inline,
    /// Zero inline positioning styles — 100% controlled by consumer CSS.
    Unstyled,
}

impl InspectorPlacement {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TopRight => "top-right",
            Self::BottomLeft => "bottom-left",
            Self::Inline => "inline",
            Self::Unstyled => "unstyled",
        }
    }
}
