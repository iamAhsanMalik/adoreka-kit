//! Sorted/joined-space brush/zoom anchor capture and resolution for live streaming charts.

#[cfg(any(feature = "cartesian", feature = "candlestick"))]
mod inner;

use std::collections::BTreeSet;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::data::ChartData;

use super::config::SceneConfig;

/// Persistent anchor describing an active brush/zoom window across live streaming updates.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum BrushAnchor {
    /// Sorted continuous X endpoints `(x_start, x_end)` for `Linear` or `Time` axes.
    ContinuousX(f64, f64),
    /// Inclusive `(start_label, end_label)` in sorted or `join_by_label` dataset space.
    Labels(String, String),
}

/// Captures a [`BrushAnchor`] for `cfg.brush_range` in the exact sorted/joined dataset space
/// used by scene compilation (storing continuous X values when available, or exact inclusive
/// start/end raw labels — never truncated grouped candle labels).
pub fn capture_brush_anchor(
    data: ChartData<'_>,
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
) -> Option<BrushAnchor> {
    #[cfg(any(feature = "cartesian", feature = "candlestick"))]
    {
        inner::capture_impl(data, hidden_series, cfg)
    }
    #[cfg(not(any(feature = "cartesian", feature = "candlestick")))]
    {
        let _ = (data, hidden_series, cfg);
        None
    }
}

/// Resolves a previously captured [`BrushAnchor`] back into an inclusive `(lo, hi)` window in
/// the current sorted/joined dataset space. Uses O(1) endpoint fast-paths and O(log N) binary
/// search on continuous axes without cloning all raw labels.
pub fn resolve_brush_anchor(
    data: ChartData<'_>,
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
    anchor: Option<&BrushAnchor>,
) -> Option<(usize, usize)> {
    #[cfg(any(feature = "cartesian", feature = "candlestick"))]
    {
        inner::resolve_impl(data, hidden_series, cfg, anchor)
    }
    #[cfg(not(any(feature = "cartesian", feature = "candlestick")))]
    {
        let _ = (data, hidden_series, cfg, anchor);
        None
    }
}

/// Resolves the exact inclusive raw `(start_label, end_label)` for `cfg.brush_range` in sorted
/// or joined dataset space (returning the **last** raw candle label on aggregated OHLC groups).
pub fn resolve_brush_labels(
    data: ChartData<'_>,
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
) -> Option<(String, String)> {
    #[cfg(any(feature = "cartesian", feature = "candlestick"))]
    {
        inner::resolve_labels_impl(data, hidden_series, cfg)
    }
    #[cfg(not(any(feature = "cartesian", feature = "candlestick")))]
    {
        let _ = (data, hidden_series, cfg);
        None
    }
}
