//! Hit-testing buckets, summary stats, renderer selection, and scene warnings.

use std::borrow::Cow;
use std::sync::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::super::format::format_compact_number;
use super::scene::SceneIr;
#[cfg(feature = "serde")]
use super::{nan_f64_serde, nan_opt_f64_serde, nan_vec_serde};
use crate::data::YAxisSide;

/// Compact tooltip row sharing series `name` and `color` via `Arc<str>` (zero per-point String
/// clones) and formatting numeric values lazily on hover unless a custom `value` is provided.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TooltipRow {
    /// Configured `name` value (name).
    pub name: Arc<str>,
    /// Configured `color` value (color).
    pub color: Arc<str>,
    /// Configured `raw` value (raw).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub raw: f64,
    /// Configured `value` value (value).
    pub value: Option<String>,
    /// Configured `px` value (px).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub px: Option<f64>,
    /// Configured `py` value (py).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub py: Option<f64>,
    /// Configured `y_axis` value (y axis).
    #[cfg_attr(feature = "serde", serde(default))]
    pub y_axis: YAxisSide,
}

impl TooltipRow {
    /// Returns the formatted display string, formatting `self.raw` lazily on demand.
    #[inline]
    pub fn display_value(&self) -> Cow<'_, str> {
        match &self.value {
            Some(s) => Cow::Borrowed(s.as_str()),
            None => Cow::Owned(format_compact_number(self.raw)),
        }
    }
}

/// Type `HitBucket`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HitBucket {
    /// Configured `index` value (index).
    pub index: usize,
    /// Configured `label` value (label).
    pub label: String,
    /// Configured `x` value (x).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub x: Option<f64>,
    /// Configured `y` value (y).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub y: Option<f64>,
    /// Configured `in_r` value (in r).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub in_r: Option<f64>,
    /// Configured `out_r` value (out r).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub out_r: Option<f64>,
    /// Configured `start_deg` value (start deg).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub start_deg: Option<f64>,
    /// Configured `end_deg` value (end deg).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub end_deg: Option<f64>,
    /// Optional override for summary totals, analytics, and peak callout (e.g. `Close` for
    /// Candlestick or Left-axis sum for Dual Y-Axis charts).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub primary_value: Option<f64>,
    /// Configured `rows` value (rows).
    pub rows: Vec<TooltipRow>,
}

impl HitBucket {
    /// Returns `primary_value` when finite, otherwise the sum of finite row values.
    /// Returns `None` when neither `primary_value` nor any row is finite.
    #[inline]
    pub(crate) fn summary_value(&self) -> Option<f64> {
        if let Some(v) = self.primary_value {
            return v.is_finite().then_some(v);
        }
        let mut sum = 0.0_f64;
        let mut has_finite = false;
        let mut max_abs = 0.0_f64;
        for r in &self.rows {
            if r.raw.is_finite() {
                sum += r.raw;
                max_abs = max_abs.max(r.raw.abs());
                has_finite = true;
            }
        }
        if !has_finite {
            return None;
        }
        if sum.is_finite() {
            return Some(sum);
        }
        if max_abs > 0.0 {
            let scaled: f64 =
                self.rows.iter().filter(|r| r.raw.is_finite()).map(|r| r.raw / max_abs).sum();
            let recovered = scaled * max_abs;
            return recovered.is_finite().then_some(recovered);
        }
        None
    }
}

/// Precomputed summary statistics attached to [`SceneIr`] so tooltip analytics run in `O(log N)`
/// time with zero heap allocations on every pointer hover, plus inclusive `source_spans` mapping
/// visible buckets back to raw dataset index ranges for full-resolution brush/zoom and OHLC.
#[derive(Debug, Clone, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SceneStats {
    /// Configured `sum_abs` value (sum abs).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub sum_abs: f64,
    /// Configured `sum_signed` value (sum signed).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub sum_signed: f64,
    /// Configured `bucket_totals` value (bucket totals).
    #[cfg_attr(feature = "serde", serde(with = "nan_vec_serde"))]
    pub bucket_totals: Vec<f64>,
    /// Configured `sorted_desc_totals` value (sorted desc totals).
    #[cfg_attr(feature = "serde", serde(with = "nan_vec_serde"))]
    pub sorted_desc_totals: Vec<f64>,
    /// Parallel to `SceneIr::hit_buckets` when brushed, LTTB-downsampled, or OHLC-aggregated;
    /// empty when buckets are 1:1 with the input dataset.
    pub source_spans: Vec<(usize, usize)>,
    /// Compiled draw-primitive complexity (max of `ops.len()` and total plotted samples),
    /// used by `RendererMode::Auto` / [`should_use_canvas`].
    pub render_complexity: usize,
}

/// Input length above which [`crate::data::DownsampleMode::Auto`] applies a plot-width-derived
/// adaptive cap when `SceneConfig::max_points` is `None`.
pub const ADAPTIVE_AUTO_THRESHOLD: usize = 4_000;

/// Pure-Rust renderer selection helper used by `ChartContext::active_renderer` on `wasm32`.
/// Returns `true` when the compiled scene should render with HTML5 `Canvas2D` instead of SVG.
#[inline]
pub fn should_use_canvas(
    mode: crate::data::RendererMode,
    scene: &SceneIr,
    threshold: usize,
) -> bool {
    match mode {
        crate::data::RendererMode::Canvas => true,
        crate::data::RendererMode::Svg => false,
        crate::data::RendererMode::Auto => scene.render_complexity() >= threshold,
    }
}

/// Enumeration `HitMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum HitMode {
    /// `CartesianX` variant.
    CartesianX,
    /// `CartesianY` variant.
    CartesianY,
    /// `Cartesian2D` variant — 2D Euclidean hit-testing over X-sorted buckets (Scatter).
    Cartesian2D,
    /// `PolarSlice` variant.
    PolarSlice,
    /// `PolarRing` variant.
    PolarRing,
    /// `PolarRadar` variant.
    PolarRadar,
}

/// Non-fatal diagnostic emitted during scene compilation so silent fallbacks and duplicate
/// label collisions are visible to callers.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum SceneWarning {
    /// Requested continuous [`crate::scene::XScaleKind`] (`Linear` or `Time`) fell back to
    /// `Category` because at least one coordinate or label could not be parsed or was non-finite.
    XScaleFallback {
        /// Public API item.
        requested: crate::scene::XScaleKind,
        /// Public API item.
        failed_index: usize,
        /// Public API item.
        failed_label: String,
    },
    /// `join_by_label` encountered duplicate labels within a single series and resolved them
    /// according to [`crate::scene::JoinDuplicatePolicy`].
    DuplicateJoinedLabel {
        /// Public API item.
        series_name: Arc<str>,
        /// Public API item.
        label: String,
        /// Public API item.
        occurrences: usize,
    },
}
