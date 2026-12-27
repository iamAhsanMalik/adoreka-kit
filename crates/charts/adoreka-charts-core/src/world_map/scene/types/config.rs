//! Configuration structs controlling world map compilation and progressive label density.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::ChoroplethScale;

/// Zoom thresholds and cap controlling progressive on-map country labels.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CountryLabelConfig {
    /// Minimum zoom level at which major countries (`area_km2 >= 1_200_000`) appear.
    pub major_min_zoom: f64,
    /// Minimum zoom level at which medium countries (`area_km2 >= 250_000`) appear.
    pub medium_min_zoom: f64,
    /// Minimum zoom level at which smaller countries appear.
    pub small_min_zoom: f64,
    /// Maximum number of non-overlapping country labels rendered simultaneously.
    pub max_labels: usize,
}

impl Default for CountryLabelConfig {
    fn default() -> Self {
        Self { major_min_zoom: 0.9, medium_min_zoom: 1.6, small_min_zoom: 2.6, max_labels: 48 }
    }
}

impl CountryLabelConfig {
    /// Returns a panic-safe copy with finite monotonic thresholds.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let major = if self.major_min_zoom.is_finite() {
            self.major_min_zoom.clamp(0.5, 12.0)
        } else {
            0.9
        };
        let medium = if self.medium_min_zoom.is_finite() {
            self.medium_min_zoom.clamp(major, 12.0)
        } else {
            major.max(1.6)
        };
        let small = if self.small_min_zoom.is_finite() {
            self.small_min_zoom.clamp(medium, 12.0)
        } else {
            medium.max(2.6)
        };
        Self {
            major_min_zoom: major,
            medium_min_zoom: medium,
            small_min_zoom: small,
            max_labels: self.max_labels.min(177),
        }
    }
}

/// Configuration options controlling [`super::super::build_world_map_scene_with_config`] and
/// [`super::super::build_world_map_scene_full`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct WorldMapConfig {
    /// Minimum clamped scene width in SVG user units.
    pub min_width: f64,
    /// Minimum clamped scene height in SVG user units.
    pub min_height: f64,
    /// Maximum clamped scene width/height in SVG user units.
    pub max_dimension: f64,
    /// Fallback width when the caller provides a non-finite value.
    pub fallback_width: f64,
    /// Fallback height when the caller provides a non-finite value.
    pub fallback_height: f64,
    /// Number of spherical interpolation segments per great-circle route.
    pub route_steps: usize,
    /// Normalization scale used for choropleth country intensities.
    #[cfg_attr(feature = "serde", serde(default))]
    pub choropleth_scale: ChoroplethScale,
    /// Whether zoom-aware progressive country labels are laid out into the scene.
    #[cfg_attr(feature = "serde", serde(default))]
    pub show_country_labels: bool,
    /// Zoom gating and collision cap for progressive country labels.
    #[cfg_attr(feature = "serde", serde(default))]
    pub country_label_config: CountryLabelConfig,
}

impl Default for WorldMapConfig {
    fn default() -> Self {
        Self {
            min_width: 60.0,
            min_height: 60.0,
            max_dimension: 16_384.0,
            fallback_width: 880.0,
            fallback_height: 410.0,
            route_steps: 36,
            choropleth_scale: ChoroplethScale::Linear,
            show_country_labels: false,
            country_label_config: CountryLabelConfig::default(),
        }
    }
}

impl WorldMapConfig {
    /// Sets the minimum clamped viewport dimensions.
    #[must_use]
    pub const fn with_min_size(mut self, min_width: f64, min_height: f64) -> Self {
        self.min_width = min_width;
        self.min_height = min_height;
        self
    }

    /// Sets the maximum clamped viewport dimension.
    #[must_use]
    pub const fn with_max_dimension(mut self, max_dimension: f64) -> Self {
        self.max_dimension = max_dimension;
        self
    }

    /// Sets fallback viewport dimensions used when callers pass non-finite values.
    #[must_use]
    pub const fn with_fallback_size(mut self, width: f64, height: f64) -> Self {
        self.fallback_width = width;
        self.fallback_height = height;
        self
    }

    /// Sets the number of spherical interpolation segments per great-circle route.
    #[must_use]
    pub const fn with_route_steps(mut self, steps: usize) -> Self {
        self.route_steps = steps;
        self
    }

    /// Sets the choropleth normalization scale (`Linear`, `Log`, or `Quantile`).
    #[must_use]
    pub const fn with_choropleth_scale(mut self, scale: ChoroplethScale) -> Self {
        self.choropleth_scale = scale;
        self
    }

    /// Enables or disables zoom-aware progressive country labels.
    #[must_use]
    pub const fn with_country_labels(mut self, show: bool) -> Self {
        self.show_country_labels = show;
        self
    }

    /// Sets zoom gating and collision caps for progressive country labels.
    #[must_use]
    pub const fn with_country_label_config(mut self, config: CountryLabelConfig) -> Self {
        self.country_label_config = config;
        self
    }

    /// Returns a panic-safe copy with finite positive bounds, `max_dimension >= min_*`,
    /// clamped fallbacks, and `route_steps >= 1`.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let min_w =
            if self.min_width.is_finite() && self.min_width > 0.0 { self.min_width } else { 60.0 };
        let min_h = if self.min_height.is_finite() && self.min_height > 0.0 {
            self.min_height
        } else {
            60.0
        };
        let req_max = if self.max_dimension.is_finite() && self.max_dimension > 0.0 {
            self.max_dimension
        } else {
            16_384.0
        };
        let max_dim = req_max.max(min_w).max(min_h);
        let fb_w = if self.fallback_width.is_finite() {
            self.fallback_width.clamp(min_w, max_dim)
        } else {
            880.0_f64.clamp(min_w, max_dim)
        };
        let fb_h = if self.fallback_height.is_finite() {
            self.fallback_height.clamp(min_h, max_dim)
        } else {
            410.0_f64.clamp(min_h, max_dim)
        };
        Self {
            min_width: min_w,
            min_height: min_h,
            max_dimension: max_dim,
            fallback_width: fb_w,
            fallback_height: fb_h,
            route_steps: self.route_steps.max(1),
            choropleth_scale: self.choropleth_scale,
            show_country_labels: self.show_country_labels,
            country_label_config: self.country_label_config.sanitized(),
        }
    }
}
