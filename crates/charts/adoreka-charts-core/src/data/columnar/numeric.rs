//! Owned and borrowed columnar numeric series (`NumericSeries`, `NumericSeriesRef`).

use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::super::{ChartSeries, DataPoint, YAxisSide};
use super::ColumnarError;

#[cfg(feature = "serde")]
#[derive(Deserialize)]
struct RawNumericSeries {
    name: Arc<str>,
    x: Option<Vec<f64>>,
    y: Vec<f64>,
    #[serde(default)]
    color: Option<Arc<str>>,
    #[serde(default)]
    y_axis: YAxisSide,
}

#[cfg(feature = "serde")]
impl TryFrom<RawNumericSeries> for NumericSeries {
    type Error = ColumnarError;

    fn try_from(raw: RawNumericSeries) -> Result<Self, Self::Error> {
        let mut s = match raw.x {
            Some(x) => Self::try_with_x(raw.name, x, raw.y)?,
            None => Self::new(raw.name, raw.y),
        };
        s.color = raw.color;
        s.y_axis = raw.y_axis;
        Ok(s)
    }
}

/// Owned columnar numeric series without per-point `String` allocations.
///
/// Fields are private so `x` and `y` lengths can never drift out of sync (including during
/// deserialization via `serde(try_from = ...)`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RawNumericSeries"))]
pub struct NumericSeries {
    name: Arc<str>,
    x: Option<Vec<f64>>,
    y: Vec<f64>,
    #[cfg_attr(feature = "serde", serde(default))]
    color: Option<Arc<str>>,
    #[cfg_attr(feature = "serde", serde(default))]
    y_axis: YAxisSide,
}

impl NumericSeries {
    /// Creates an evenly indexed numeric series from `y` values alone.
    #[must_use]
    pub fn new(name: impl Into<Arc<str>>, y: Vec<f64>) -> Self {
        Self { name: name.into(), x: None, y, color: None, y_axis: YAxisSide::Left }
    }

    /// Creates an empty evenly indexed numeric series pre-allocated for `capacity` samples.
    #[must_use]
    pub fn with_capacity(name: impl Into<Arc<str>>, capacity: usize) -> Self {
        Self {
            name: name.into(),
            x: None,
            y: Vec::with_capacity(capacity),
            color: None,
            y_axis: YAxisSide::Left,
        }
    }

    /// Creates an empty `(x, y)` numeric series pre-allocated for `capacity` samples.
    #[must_use]
    pub fn with_xy_capacity(name: impl Into<Arc<str>>, capacity: usize) -> Self {
        Self {
            name: name.into(),
            x: Some(Vec::with_capacity(capacity)),
            y: Vec::with_capacity(capacity),
            color: None,
            y_axis: YAxisSide::Left,
        }
    }

    /// Creates a numeric series with explicit `x` and `y` columns, rejecting length mismatches.
    pub fn try_with_x(
        name: impl Into<Arc<str>>,
        x: Vec<f64>,
        y: Vec<f64>,
    ) -> Result<Self, ColumnarError> {
        if x.len() != y.len() {
            return Err(ColumnarError::LengthMismatch { expected: y.len(), found: x.len() });
        }
        Ok(Self { name: name.into(), x: Some(x), y, color: None, y_axis: YAxisSide::Left })
    }

    /// Sets a literal CSS color override for this series.
    #[must_use]
    pub fn with_color(mut self, color: impl Into<Arc<str>>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Assigns this series to the primary (`Left`) or secondary (`Right`) Y-axis.
    #[must_use]
    pub fn with_y_axis(mut self, side: YAxisSide) -> Self {
        self.y_axis = side;
        self
    }

    /// Appends a single `y` sample to an evenly indexed series.
    /// Returns [`ColumnarError::ModeMismatch`] if this series tracks explicit `x` coordinates.
    pub fn push_y(&mut self, y: f64) -> Result<(), ColumnarError> {
        if self.x.is_some() {
            return Err(ColumnarError::ModeMismatch { expected_explicit_x: true });
        }
        self.y.push(y);
        Ok(())
    }

    /// Appends a single `(x, y)` sample to a series with explicit `x` coordinates.
    /// Returns [`ColumnarError::ModeMismatch`] if this series is evenly indexed (`x` is `None`).
    pub fn push_xy(&mut self, x: f64, y: f64) -> Result<(), ColumnarError> {
        match &mut self.x {
            Some(xs) => {
                xs.push(x);
                self.y.push(y);
                Ok(())
            }
            None => Err(ColumnarError::ModeMismatch { expected_explicit_x: false }),
        }
    }

    /// Drops the oldest `count` samples (clamped to `self.len()`), keeping `x` and `y` aligned.
    pub fn drain_oldest(&mut self, count: usize) {
        let drop_n = count.min(self.y.len());
        if drop_n == 0 {
            return;
        }
        self.y.drain(..drop_n);
        if let Some(ref mut xs) = self.x {
            xs.drain(..drop_n);
        }
    }

    /// Keeps only the most recent `max_len` samples (rolling-window helper).
    pub fn retain_latest(&mut self, max_len: usize) {
        let excess = self.y.len().saturating_sub(max_len);
        self.drain_oldest(excess);
    }

    /// Truncates the series to at most `len` samples, keeping `x` and `y` aligned.
    pub fn truncate(&mut self, len: usize) {
        self.y.truncate(len);
        if let Some(ref mut xs) = self.x {
            xs.truncate(len);
        }
    }

    /// Removes all samples while retaining allocated buffer capacity.
    pub fn clear(&mut self) {
        self.y.clear();
        if let Some(ref mut xs) = self.x {
            xs.clear();
        }
    }

    /// Decomposes this series into its owned `(name, x, y)` columns without copying.
    #[must_use]
    pub fn into_parts(self) -> (Arc<str>, Option<Vec<f64>>, Vec<f64>) {
        (self.name, self.x, self.y)
    }

    /// Series name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Optional explicit X coordinate column.
    #[must_use]
    pub fn x(&self) -> Option<&[f64]> {
        self.x.as_deref()
    }

    /// Y value column.
    #[must_use]
    pub fn y(&self) -> &[f64] {
        &self.y
    }

    /// Number of samples.
    #[must_use]
    pub fn len(&self) -> usize {
        self.y.len()
    }

    /// Returns `true` if the series contains no samples.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.y.is_empty()
    }

    /// Optional literal CSS color override.
    #[must_use]
    pub fn color(&self) -> Option<&str> {
        self.color.as_deref()
    }

    /// Assigned Y-axis side.
    #[must_use]
    pub fn y_axis(&self) -> YAxisSide {
        self.y_axis
    }

    /// Borrows this series as a zero-copy [`NumericSeriesRef`], preserving color and axis side.
    #[must_use]
    pub fn as_ref(&self) -> NumericSeriesRef<'_> {
        NumericSeriesRef {
            name: &self.name,
            x: self.x.as_deref(),
            y: &self.y,
            color: self.color.as_deref(),
            y_axis: self.y_axis,
        }
    }

    /// Materializes a [`ChartSeries`] for APIs that still take owned [`DataPoint`] slices.
    #[must_use]
    pub fn to_chart_series(&self) -> ChartSeries {
        let mut points = Vec::with_capacity(self.y.len());
        for (idx, &val) in self.y.iter().enumerate() {
            let label = match &self.x {
                Some(xs) => xs[idx].to_string(),
                None => idx.to_string(),
            };
            points.push(DataPoint::new(label, val));
        }
        let mut s = ChartSeries::new(self.name.as_ref(), points).with_y_axis(self.y_axis);
        if let Some(ref c) = self.color {
            s = s.with_color(c.as_ref());
        }
        s
    }
}

/// Zero-copy borrowed view over numeric columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericSeriesRef<'a> {
    name: &'a str,
    x: Option<&'a [f64]>,
    y: &'a [f64],
    color: Option<&'a str>,
    y_axis: YAxisSide,
}

impl<'a> NumericSeriesRef<'a> {
    /// Borrows an evenly indexed slice of `y` values with zero allocations.
    #[must_use]
    pub const fn from_y(name: &'a str, y: &'a [f64]) -> Self {
        Self { name, x: None, y, color: None, y_axis: YAxisSide::Left }
    }

    /// Borrows explicit `x` and `y` slices after checking equal lengths.
    pub fn try_new(name: &'a str, x: &'a [f64], y: &'a [f64]) -> Result<Self, ColumnarError> {
        if x.len() != y.len() {
            return Err(ColumnarError::LengthMismatch { expected: y.len(), found: x.len() });
        }
        Ok(Self { name, x: Some(x), y, color: None, y_axis: YAxisSide::Left })
    }

    /// Sets a literal CSS color override.
    #[must_use]
    pub const fn with_color(mut self, color: &'a str) -> Self {
        self.color = Some(color);
        self
    }

    /// Assigns this series to the primary (`Left`) or secondary (`Right`) Y-axis.
    #[must_use]
    pub const fn with_y_axis(mut self, side: YAxisSide) -> Self {
        self.y_axis = side;
        self
    }

    /// Series name.
    #[must_use]
    pub const fn name(&self) -> &'a str {
        self.name
    }

    /// Optional explicit X coordinate slice.
    #[must_use]
    pub const fn x(&self) -> Option<&'a [f64]> {
        self.x
    }

    /// Y value slice.
    #[must_use]
    pub const fn y(&self) -> &'a [f64] {
        self.y
    }

    /// Number of samples.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.y.len()
    }

    /// Returns `true` if the series contains no samples.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.y.is_empty()
    }

    /// Optional literal CSS color override.
    #[must_use]
    pub const fn color(&self) -> Option<&'a str> {
        self.color
    }

    /// Assigned Y-axis side.
    #[must_use]
    pub const fn y_axis(&self) -> YAxisSide {
        self.y_axis
    }
}
