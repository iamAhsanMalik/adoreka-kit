//! Core point, series, and OHLC candlestick record types plus default palette.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::{SeriesKind, YAxisSide};

/// Single labeled numeric data point.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DataPoint {
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `value` value (value).
    pub value: f64,
    /// Configured `color` value (color).
    pub color: Option<String>,
}

impl DataPoint {
    /// Returns or computes `new`.
    pub fn new(label: impl Into<String>, value: f64) -> Self {
        Self { label: label.into(), value, color: None }
    }

    /// Returns or computes `with_color`.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }
}

/// Named data series (assignable to the primary `Left` or secondary `Right` Y-axis).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ChartSeries {
    /// Configured `name` value (name).
    pub name: String,
    /// Configured `points` value (points).
    pub points: Vec<DataPoint>,
    /// Configured `color` value (color).
    pub color: Option<String>,
    /// Configured `y_axis` value (y axis).
    #[cfg_attr(feature = "serde", serde(default))]
    pub y_axis: YAxisSide,
    /// Optional per-series mark override for composed Cartesian charts.
    #[cfg_attr(feature = "serde", serde(default))]
    pub kind: Option<SeriesKind>,
}

impl ChartSeries {
    /// Returns or computes `new`.
    pub fn new(name: impl Into<String>, points: Vec<DataPoint>) -> Self {
        Self { name: name.into(), points, color: None, y_axis: YAxisSide::Left, kind: None }
    }

    /// Returns or computes `with_color`.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Assigns this series to the primary (`Left`) or secondary (`Right`) Y-axis.
    #[must_use]
    pub fn with_y_axis(mut self, side: YAxisSide) -> Self {
        self.y_axis = side;
        self
    }

    /// Overrides the chart-level geometry kind for this individual series.
    #[must_use]
    pub const fn with_kind(mut self, kind: SeriesKind) -> Self {
        self.kind = Some(kind);
        self
    }
}

/// Financial OHLC candlestick bar.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Candle {
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `open` value (open).
    pub open: f64,
    /// Configured `high` value (high).
    pub high: f64,
    /// Configured `low` value (low).
    pub low: f64,
    /// Configured `close` value (close).
    pub close: f64,
}

impl Candle {
    /// Creates a new OHLC candlestick bar.
    pub fn new(label: impl Into<String>, open: f64, high: f64, low: f64, close: f64) -> Self {
        Self { label: label.into(), open, high, low, close }
    }

    /// Returns `true` if all four OHLC fields are finite and satisfy
    /// `low <= open.min(close)` and `high >= open.max(close)`.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.open.is_finite()
            && self.high.is_finite()
            && self.low.is_finite()
            && self.close.is_finite()
            && self.high >= self.open.max(self.close)
            && self.low <= self.open.min(self.close)
            && self.low <= self.high
    }

    /// Returns a copy whose `high` and `low` are expanded when finite so
    /// `low <= open.min(close)` and `high >= open.max(close)` hold.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let mut out = self.clone();
        if out.open.is_finite() && out.close.is_finite() {
            let body_hi = out.open.max(out.close);
            let body_lo = out.open.min(out.close);
            if out.high.is_finite() {
                out.high = out.high.max(body_hi);
            }
            if out.low.is_finite() {
                out.low = out.low.min(body_lo);
            }
        }
        if out.high.is_finite() && out.low.is_finite() && out.low > out.high {
            std::mem::swap(&mut out.low, &mut out.high);
        }
        out
    }
}

/// Default semantic palette (consumers can override via `palette` prop or CSS variables).
pub const DEFAULT_PALETTE: &[&str] =
    &["#6366f1", "#38bdf8", "#22c55e", "#f59e0b", "#ec4899", "#a78bfa"];

/// Compact human-readable number formatter delegating to [`crate::scene::format_compact_number`]
/// as the single source of truth.
#[inline]
pub fn format_number(val: f64) -> String {
    crate::scene::format_compact_number(val)
}
