//! Public configuration and compiled scene-IR types for the `world_map` engine.

mod config;
mod projected;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use config::{CountryLabelConfig, WorldMapConfig};
pub use projected::{
    PinnedCountryCallout, PlacedCallout, PlacedCountryLabel, ProjectedCountry, ProjectedMarker,
    ProjectedRoute, ProjectedWorldScene,
};

/// Choropleth color normalization scale mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChoroplethScale {
    /// Linear ratio against the maximum positive country value (default).
    #[default]
    Linear,
    /// Logarithmic scaling (`ln`) for heavily skewed distributions (guards `<= 0.0`, `NaN`, `inf`).
    Log,
    /// Rank/quantile scaling mapping countries evenly across percentile bands (handles ties cleanly).
    Quantile,
}

impl ChoroplethScale {
    /// Stable kebab-case identifier for `data-*` attributes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Log => "log",
            Self::Quantile => "quantile",
        }
    }

    /// Human-readable display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Log => "Log",
            Self::Quantile => "Quantile",
        }
    }
}

/// Optional status classification for [`MapMarker`] bubbles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MarkerStatus {
    /// Generic neutral marker (default).
    #[default]
    Normal,
    /// Operational / healthy status indicator.
    Healthy,
    /// Warning / degraded status indicator.
    Degraded,
    /// Critical / outage status indicator.
    Outage,
}

impl MarkerStatus {
    /// Stable kebab-case status attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Outage => "outage",
        }
    }

    /// Human-readable label for tooltips and accessibility tables.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Healthy => "Healthy",
            Self::Degraded => "Degraded",
            Self::Outage => "Outage",
        }
    }

    /// Default semantic fill color when a marker omits an explicit `color`.
    pub const fn default_color(self) -> &'static str {
        match self {
            Self::Normal => "#6366f1",
            Self::Healthy => "#22c55e",
            Self::Degraded => "#f59e0b",
            Self::Outage => "#ef4444",
        }
    }
}

/// Arbitrary geographic point marker / proportional bubble rendered on the map.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MapMarker {
    /// Configured `id` value (id).
    pub id: String,
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Optional numeric metric used to scale marker bubble radius proportionally.
    #[cfg_attr(feature = "serde", serde(default))]
    pub value: Option<f64>,
    /// Optional explicit CSS fill color overriding status/default color.
    #[cfg_attr(feature = "serde", serde(default))]
    pub color: Option<String>,
    /// Optional semantic status indicator.
    #[cfg_attr(feature = "serde", serde(default))]
    pub status: Option<MarkerStatus>,
    /// Enables a subtle pulsing ring animation (respects `prefers-reduced-motion`).
    #[cfg_attr(feature = "serde", serde(default))]
    pub pulse: bool,
}

impl MapMarker {
    /// Creates a new geographic marker at `(lon, lat)` in WGS84 degrees.
    pub fn new(id: impl Into<String>, label: impl Into<String>, lon: f64, lat: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            lon,
            lat,
            value: None,
            color: None,
            status: None,
            pulse: false,
        }
    }

    /// Attaches a positive metric value for proportional radius scaling.
    #[must_use]
    pub const fn with_value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// Sets an explicit CSS color for this marker.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Sets an optional semantic [`MarkerStatus`].
    #[must_use]
    pub const fn with_status(mut self, status: MarkerStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Enables or disables the pulsing ring indicator.
    #[must_use]
    pub const fn with_pulse(mut self, pulse: bool) -> Self {
        self.pulse = pulse;
        self
    }
}
