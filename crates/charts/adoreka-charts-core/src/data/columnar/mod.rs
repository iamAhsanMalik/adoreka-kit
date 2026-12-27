//! Columnar numeric and categorical series types for zero-clone ingestion, streaming updates,
//! and invariant-checked deserialization.

mod categorical;
mod numeric;
#[cfg(test)]
mod tests;

use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::ChartSeries;

pub use categorical::{CategoricalSeries, CategoricalSeriesRef, LabelSlice};
pub use numeric::{NumericSeries, NumericSeriesRef};

/// Validation error returned by columnar series constructors, mutators, and deserialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum ColumnarError {
    /// The `x` (or `labels`) slice length does not match `y` (or `values`).
    LengthMismatch {
        /// Expected number of elements.
        expected: usize,
        /// Actual number of elements provided.
        found: usize,
    },
    /// A streaming push method did not match whether the series stores explicit `x` coordinates.
    ModeMismatch {
        /// `true` when the series requires `push_xy`; `false` when it requires `push_y`.
        expected_explicit_x: bool,
    },
}

impl fmt::Display for ColumnarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "column length mismatch: expected {expected}, found {found}")
            }
            Self::ModeMismatch { expected_explicit_x: true } => {
                write!(f, "cannot push_y onto a series with explicit x coordinates; use push_xy")
            }
            Self::ModeMismatch { expected_explicit_x: false } => write!(
                f,
                "cannot push_xy onto an evenly indexed series without x coordinates; use push_y"
            ),
        }
    }
}

impl std::error::Error for ColumnarError {}

/// Unified borrowed input view accepted by chart scene builders.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum ChartData<'a> {
    /// Owned point-based [`ChartSeries`] slice.
    Series(&'a [ChartSeries]),
    /// Zero-copy borrowed [`NumericSeriesRef`] slice.
    Numeric(&'a [NumericSeriesRef<'a>]),
    /// Owned [`NumericSeries`] slice (no temporary `Vec<NumericSeriesRef>` required).
    NumericOwned(&'a [NumericSeries]),
    /// Zero-copy borrowed [`CategoricalSeriesRef`] slice (supports `&[&str]` and `&[Arc<str>]`).
    Categorical(&'a [CategoricalSeriesRef<'a>]),
    /// Owned [`CategoricalSeries`] slice.
    CategoricalOwned(&'a [CategoricalSeries]),
    /// OHLC [`Candle`](super::Candle) slice for candlestick charts.
    Candles(&'a [super::Candle]),
}
