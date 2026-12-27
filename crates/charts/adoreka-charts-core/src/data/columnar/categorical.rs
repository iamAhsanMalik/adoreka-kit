//! Owned and borrowed columnar categorical series (`CategoricalSeries`, `LabelSlice`, `CategoricalSeriesRef`).

use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::super::{ChartSeries, DataPoint, YAxisSide};
use super::ColumnarError;

#[cfg(feature = "serde")]
#[derive(Deserialize)]
struct RawCategoricalSeries {
    name: Arc<str>,
    labels: Vec<Arc<str>>,
    values: Vec<f64>,
    #[serde(default)]
    color: Option<Arc<str>>,
    #[serde(default)]
    y_axis: YAxisSide,
}

#[cfg(feature = "serde")]
impl TryFrom<RawCategoricalSeries> for CategoricalSeries {
    type Error = ColumnarError;

    fn try_from(raw: RawCategoricalSeries) -> Result<Self, Self::Error> {
        let mut s = Self::try_new(raw.name, raw.labels, raw.values)?;
        s.color = raw.color;
        s.y_axis = raw.y_axis;
        Ok(s)
    }
}

/// Owned columnar categorical series storing shared `Arc<str>` labels separately from values.
///
/// Fields are private so `labels` and `values` lengths can never drift out of sync (including
/// during deserialization via `serde(try_from = ...)`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "RawCategoricalSeries"))]
pub struct CategoricalSeries {
    name: Arc<str>,
    labels: Vec<Arc<str>>,
    values: Vec<f64>,
    #[cfg_attr(feature = "serde", serde(default))]
    color: Option<Arc<str>>,
    #[cfg_attr(feature = "serde", serde(default))]
    y_axis: YAxisSide,
}

impl CategoricalSeries {
    /// Creates an empty categorical series pre-allocated for `capacity` entries.
    #[must_use]
    pub fn with_capacity(name: impl Into<Arc<str>>, capacity: usize) -> Self {
        Self {
            name: name.into(),
            labels: Vec::with_capacity(capacity),
            values: Vec::with_capacity(capacity),
            color: None,
            y_axis: YAxisSide::Left,
        }
    }

    /// Creates a categorical series after checking that `labels` and `values` have equal length.
    pub fn try_new(
        name: impl Into<Arc<str>>,
        labels: Vec<Arc<str>>,
        values: Vec<f64>,
    ) -> Result<Self, ColumnarError> {
        if labels.len() != values.len() {
            return Err(ColumnarError::LengthMismatch {
                expected: values.len(),
                found: labels.len(),
            });
        }
        Ok(Self { name: name.into(), labels, values, color: None, y_axis: YAxisSide::Left })
    }

    /// Sets a literal CSS color override.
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

    /// Appends a single `(label, value)` entry.
    pub fn push(&mut self, label: impl Into<Arc<str>>, value: f64) {
        self.labels.push(label.into());
        self.values.push(value);
    }

    /// Drops the oldest `count` entries (clamped to `self.len()`).
    pub fn drain_oldest(&mut self, count: usize) {
        let drop_n = count.min(self.values.len());
        if drop_n == 0 {
            return;
        }
        self.labels.drain(..drop_n);
        self.values.drain(..drop_n);
    }

    /// Keeps only the most recent `max_len` entries (rolling-window helper).
    pub fn retain_latest(&mut self, max_len: usize) {
        let excess = self.values.len().saturating_sub(max_len);
        self.drain_oldest(excess);
    }

    /// Truncates the series to at most `len` entries.
    pub fn truncate(&mut self, len: usize) {
        self.labels.truncate(len);
        self.values.truncate(len);
    }

    /// Removes all entries while retaining allocated buffer capacity.
    pub fn clear(&mut self) {
        self.labels.clear();
        self.values.clear();
    }

    /// Decomposes this series into its owned `(name, labels, values)` columns without copying.
    #[must_use]
    pub fn into_parts(self) -> (Arc<str>, Vec<Arc<str>>, Vec<f64>) {
        (self.name, self.labels, self.values)
    }

    /// Series name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Category label slice.
    #[must_use]
    pub fn labels(&self) -> &[Arc<str>] {
        &self.labels
    }

    /// Numeric value slice.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if the series contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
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

    /// Borrows this series as a zero-copy [`CategoricalSeriesRef`], preserving color and axis side.
    #[must_use]
    pub fn as_ref(&self) -> CategoricalSeriesRef<'_> {
        CategoricalSeriesRef {
            name: &self.name,
            labels: LabelSlice::ArcStr(&self.labels),
            values: &self.values,
            color: self.color.as_deref(),
            y_axis: self.y_axis,
        }
    }

    /// Materializes a [`ChartSeries`] for APIs that still take owned [`DataPoint`] slices.
    #[must_use]
    pub fn to_chart_series(&self) -> ChartSeries {
        let points = self
            .labels
            .iter()
            .zip(self.values.iter().copied())
            .map(|(lbl, val)| DataPoint::new(lbl.as_ref(), val))
            .collect();
        let mut s = ChartSeries::new(self.name.as_ref(), points).with_y_axis(self.y_axis);
        if let Some(ref c) = self.color {
            s = s.with_color(c.as_ref());
        }
        s
    }
}

/// Zero-copy borrowed slice of category labels supporting both `&[&str]` and `&[Arc<str>]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelSlice<'a> {
    /// Borrowed slice of plain string slices (`&[&str]`).
    Str(&'a [&'a str]),
    /// Borrowed slice of shared `Arc<str>` labels (`&[Arc<str>]`).
    ArcStr(&'a [Arc<str>]),
}

impl<'a> LabelSlice<'a> {
    /// Number of labels in this slice.
    #[must_use]
    pub const fn len(&self) -> usize {
        match self {
            Self::Str(s) => s.len(),
            Self::ArcStr(s) => s.len(),
        }
    }

    /// Returns `true` if this slice is empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Retrieves the label at index `i` without allocating.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<&'a str> {
        match self {
            Self::Str(s) => s.get(i).copied(),
            Self::ArcStr(s) => s.get(i).map(Arc::as_ref),
        }
    }
}

/// Zero-copy borrowed view over categorical label and numeric value columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CategoricalSeriesRef<'a> {
    name: &'a str,
    labels: LabelSlice<'a>,
    values: &'a [f64],
    color: Option<&'a str>,
    y_axis: YAxisSide,
}

impl<'a> CategoricalSeriesRef<'a> {
    /// Borrows plain `&[&str]` labels and `&[f64]` values after checking equal lengths.
    pub fn try_new(
        name: &'a str,
        labels: &'a [&'a str],
        values: &'a [f64],
    ) -> Result<Self, ColumnarError> {
        if labels.len() != values.len() {
            return Err(ColumnarError::LengthMismatch {
                expected: values.len(),
                found: labels.len(),
            });
        }
        Ok(Self {
            name,
            labels: LabelSlice::Str(labels),
            values,
            color: None,
            y_axis: YAxisSide::Left,
        })
    }

    /// Borrows `&[Arc<str>]` labels and `&[f64]` values after checking equal lengths.
    pub fn try_from_arc(
        name: &'a str,
        labels: &'a [Arc<str>],
        values: &'a [f64],
    ) -> Result<Self, ColumnarError> {
        if labels.len() != values.len() {
            return Err(ColumnarError::LengthMismatch {
                expected: values.len(),
                found: labels.len(),
            });
        }
        Ok(Self {
            name,
            labels: LabelSlice::ArcStr(labels),
            values,
            color: None,
            y_axis: YAxisSide::Left,
        })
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

    /// Borrowed category label slice.
    #[must_use]
    pub const fn labels(&self) -> LabelSlice<'a> {
        self.labels
    }

    /// Numeric value slice.
    #[must_use]
    pub const fn values(&self) -> &'a [f64] {
        self.values
    }

    /// Number of entries.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.values.len()
    }

    /// Returns `true` if the series contains no entries.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.values.is_empty()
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
