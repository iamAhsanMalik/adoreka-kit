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
    /// Automatically switches to diverging mode when negative values are present.
    #[default]
    Linear,
    /// Logarithmic scaling (`ln`) for heavily skewed positive distributions (guards `<= 0.0`, `NaN`, `inf`).
    Log,
    /// Rank/quantile scaling mapping countries evenly across percentile bands (handles ties cleanly).
    /// Automatically splits negative and positive bands when negative values are present.
    Quantile,
    /// Symmetric diverging scale centered at `0.0` for negative / neutral / positive datasets.
    Diverging,
}

impl ChoroplethScale {
    /// All built-in choropleth scale modes in display order.
    pub const ALL: &'static [Self] = &[Self::Linear, Self::Log, Self::Quantile, Self::Diverging];

    /// Stable kebab-case identifier for `data-*` attributes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Log => "log",
            Self::Quantile => "quantile",
            Self::Diverging => "diverging",
        }
    }

    /// Human-readable display label.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Linear => "Linear",
            Self::Log => "Log",
            Self::Quantile => "Quantile",
            Self::Diverging => "Diverging",
        }
    }
}

/// Semantic sign classification of a country's choropleth metric so non-positive (`<= 0.0`)
/// values are never painted with the positive sequential accent color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ChoroplethTone {
    /// No valid finite metric assigned (render with base theme land fill).
    #[default]
    None,
    /// Negative metric value (`< 0.0`, diverging negative hue).
    Negative,
    /// Exact zero metric value (`== 0.0`, neutral slate hue).
    Neutral,
    /// Positive metric value (`> 0.0`, positive accent hue).
    Positive,
}

impl ChoroplethTone {
    /// Stable kebab-case tone identifier for `data-*` attributes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Negative => "negative",
            Self::Neutral => "neutral",
            Self::Positive => "positive",
        }
    }

    /// Default CSS fill color for this tone (`None` when the country has no metric).
    pub const fn default_color(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Negative => Some("#ef4444"),
            Self::Neutral => Some("#64748b"),
            Self::Positive => Some("#6366f1"),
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
