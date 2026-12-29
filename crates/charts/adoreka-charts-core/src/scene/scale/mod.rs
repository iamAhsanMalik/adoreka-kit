//! First-class axis `Scale` abstraction (`Category`, `Linear`, `Log`, `Time`),
//! controlled axis domains (`ScaleDomain`), `ReferenceLine`, and `ReferenceBand`.
//! Re-exports [`format_compact_number`], [`ValueFormatter`], [`format_timestamp_ms`],
//! [`parse_timestamp_ms`], and [`time_ticks`].

mod log_ticks;
mod mapping;
#[cfg(test)]
mod tests;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::data::YAxisSide;

pub use super::format::{ValueFormatter, format_compact_number};
pub use super::time::{format_timestamp_ms, parse_timestamp_ms, time_ticks};
pub use log_ticks::log_ticks;
pub use mapping::Scale;

/// Optional explicit domain bounds for an axis (`min` and/or `max`).
/// Leave either bound `None` to auto-fit from the dataset.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ScaleDomain {
    /// Configured `min` value (min).
    pub min: Option<f64>,
    /// Configured `max` value (max).
    pub max: Option<f64>,
}

impl ScaleDomain {
    /// Auto-fit both minimum and maximum from the data.
    pub const fn auto() -> Self {
        Self { min: None, max: None }
    }

    /// Explicit `[min, max]` domain bounds (enforced exactly without tick expansion,
    /// with plot-box clipping enabled for controlled zoom).
    #[must_use]
    pub const fn fixed(min: f64, max: f64) -> Self {
        Self { min: Some(min), max: Some(max) }
    }

    /// Sets an explicit lower bound while leaving the upper bound auto-fitted.
    #[must_use]
    pub const fn min(min: f64) -> Self {
        Self { min: Some(min), max: None }
    }

    /// Sets an explicit upper bound while leaving the lower bound auto-fitted.
    #[must_use]
    pub const fn max(max: f64) -> Self {
        Self { min: None, max: Some(max) }
    }

    /// Returns `true` if either bound is explicitly specified.
    #[must_use]
    pub const fn is_constrained(&self) -> bool {
        self.min.is_some() || self.max.is_some()
    }

    /// Filters non-finite bounds to `None` and swaps `(min, max)` if both are finite and inverted.
    #[must_use]
    pub fn sanitize(self) -> Self {
        let mut min = self.min.filter(|v| v.is_finite());
        let mut max = self.max.filter(|v| v.is_finite());
        if let (Some(a), Some(b)) = (min, max)
            && a > b
        {
            min = Some(b);
            max = Some(a);
        }
        Self { min, max }
    }
}

/// X-axis scaling mode for Cartesian charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum XScaleKind {
    /// Evenly spaced categorical buckets (default).
    #[default]
    Category,
    /// Continuous numeric X-axis parsed from `DataPoint::label` (e.g. `"0"`, `"12.5"`).
    Linear,
    /// Continuous UTC timestamp X-axis parsed from `DataPoint::label` (Unix ms or ISO-8601).
    Time,
}

/// Y-axis scaling mode for Cartesian charts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum YScaleKind {
    /// `Linear` variant.
    #[default]
    Linear,
    /// Base-N logarithmic scale (e.g. `base = 10.0`). Non-positive values are safely clamped.
    Log {
        /// Logarithm base (e.g. `10.0`).
        base: f64,
    },
}

impl YScaleKind {
    /// Convenience constructor for a base-10 logarithmic scale.
    pub const fn log10() -> Self {
        Self::Log { base: 10.0 }
    }
}

/// Axis orientation for a [`ReferenceLine`] or [`ReferenceBand`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ReferenceAxis {
    /// Horizontal reference on the Y-axis (default).
    #[default]
    Y,
    /// Vertical reference on the X-axis.
    X,
}

/// Threshold / target reference line drawn across the Cartesian plot area.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ReferenceLine {
    /// Configured `value` value (value).
    pub value: f64,
    /// Configured `label` value (label).
    pub label: Option<String>,
    /// Configured `color` value (color).
    pub color: Option<String>,
    /// Configured `dashed` value (dashed).
    pub dashed: bool,
    /// Configured `y_axis` value (y axis).
    #[cfg_attr(feature = "serde", serde(default))]
    pub y_axis: YAxisSide,
    /// Axis orientation (`Y` horizontal default, or `X` vertical).
    #[cfg_attr(feature = "serde", serde(default))]
    pub axis: ReferenceAxis,
}

impl ReferenceLine {
    /// Returns or computes `new`.
    pub fn new(value: f64) -> Self {
        Self {
            value,
            label: None,
            color: None,
            dashed: true,
            y_axis: YAxisSide::Left,
            axis: ReferenceAxis::Y,
        }
    }

    /// Returns or computes `with_label`.
    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Returns or computes `with_color`.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Returns or computes `solid`.
    #[must_use]
    pub fn solid(mut self) -> Self {
        self.dashed = false;
        self
    }

    /// Assigns this reference line to the primary (`Left`) or secondary (`Right`) Y-axis.
    #[must_use]
    pub fn with_y_axis(mut self, side: YAxisSide) -> Self {
        self.y_axis = side;
        self
    }

    /// Places this reference line vertically along the X-axis.
    #[must_use]
    pub const fn on_x_axis(mut self) -> Self {
        self.axis = ReferenceAxis::X;
        self
    }
}

/// Shaded target zone drawn between `from` and `to` on the Y-axis or X-axis.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ReferenceBand {
    /// Configured `from` value (from).
    pub from: f64,
    /// Configured `to` value (to).
    pub to: f64,
    /// Configured `label` value (label).
    pub label: Option<String>,
    /// Configured `color` value (color).
    pub color: Option<String>,
    /// Configured `opacity` value (opacity).
    pub opacity: f64,
    /// Configured `y_axis` value (y axis).
    #[cfg_attr(feature = "serde", serde(default))]
    pub y_axis: YAxisSide,
    /// Axis orientation (`Y` horizontal default, or `X` vertical).
    #[cfg_attr(feature = "serde", serde(default))]
    pub axis: ReferenceAxis,
}

impl ReferenceBand {
    /// Returns or computes `new`.
    pub fn new(from: f64, to: f64) -> Self {
        Self {
            from,
            to,
            label: None,
            color: None,
            opacity: 0.14,
            y_axis: YAxisSide::Left,
            axis: ReferenceAxis::Y,
        }
    }

    /// Returns or computes `with_label`.
    #[must_use]
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Returns or computes `with_color`.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Returns or computes `with_opacity`.
    #[must_use]
    pub fn with_opacity(mut self, opacity: f64) -> Self {
        self.opacity = if opacity.is_finite() { opacity.clamp(0.02, 0.85) } else { 0.14 };
        self
    }

    /// Assigns this reference band to the primary (`Left`) or secondary (`Right`) Y-axis.
    #[must_use]
    pub fn with_y_axis(mut self, side: YAxisSide) -> Self {
        self.y_axis = side;
        self
    }

    /// Places this reference band vertically along the X-axis.
    #[must_use]
    pub const fn on_x_axis(mut self) -> Self {
        self.axis = ReferenceAxis::X;
        self
    }
}
