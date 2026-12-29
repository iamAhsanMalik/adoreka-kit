//! Compiled [`SceneIr`], analytics payloads, and empty scene constructor.

use std::borrow::Cow;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::super::export::{to_csv_string, to_svg_string};
use super::super::format::{ValueFormatter, format_compact_number};
use super::super::scale::Scale;
use super::hit::{HitBucket, HitMode, SceneStats, SceneWarning, TooltipRow};
use super::{LinearGradientDef, PlotBox, SceneOp};
#[cfg(feature = "serde")]
use super::{nan_f64_serde, nan_opt_f64_serde};
use crate::data::YAxisSide;

/// Complete compiled chart scene — computed once inside `use_memo`, queried in `O(log N)` on hover.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SceneIr {
    /// Configured `width` value (width).
    pub width: f64,
    /// Configured `height` value (height).
    pub height: f64,
    /// Configured `plot_box` value (plot box).
    pub plot_box: PlotBox,
    /// Configured `ops` value (ops).
    pub ops: Vec<SceneOp>,
    /// Configured `gradients` value (gradients).
    pub gradients: Vec<LinearGradientDef>,
    /// Configured `hit_buckets` value (hit buckets).
    pub hit_buckets: Vec<HitBucket>,
    /// Configured `hit_mode` value (hit mode).
    pub hit_mode: HitMode,
    /// Configured `stats` value (stats).
    pub stats: SceneStats,
    /// Optional custom value formatter inherited from `SceneConfig::y_formatter`.
    /// Skipped during serde serialization because custom formatters may wrap closures.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub formatter: Option<ValueFormatter>,
    /// Optional custom secondary value formatter inherited from `SceneConfig::y2_formatter`.
    /// Skipped during serde serialization because custom formatters may wrap closures.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub y2_formatter: Option<ValueFormatter>,
    /// Compiled X-axis scale used during scene generation (if applicable).
    pub x_scale: Option<Scale>,
    /// Compiled primary Y-axis scale used during scene generation (if applicable).
    pub y_scale: Option<Scale>,
    /// Compiled secondary Y-axis scale used during scene generation (if applicable).
    pub y2_scale: Option<Scale>,
    /// When `true`, data marks are clipped to `plot_box` (enabled automatically for fixed domains).
    pub clip_marks: bool,
    /// Non-fatal diagnostics (e.g., continuous X-scale fallback or duplicate joined labels).
    pub warnings: Vec<SceneWarning>,
}

impl SceneIr {
    /// Formats a numeric value using the scene's configured [`ValueFormatter`], or falls back
    /// to [`format_compact_number`].
    #[inline]
    pub fn format_value(&self, val: f64) -> String {
        match &self.formatter {
            Some(f) => f.format(val),
            None => format_compact_number(val),
        }
    }

    /// Formats a [`TooltipRow`] lazily using the row's assigned `y_axis` formatter when no
    /// explicit pre-formatted override string is stored on `row.value`.
    #[inline]
    pub fn format_row_value<'a>(&self, row: &'a TooltipRow) -> Cow<'a, str> {
        if let Some(ref s) = row.value {
            return Cow::Borrowed(s.as_str());
        }
        if !row.raw.is_finite() {
            return Cow::Borrowed("—");
        }
        let fmt = match row.y_axis {
            YAxisSide::Right => self.y2_formatter.as_ref().or(self.formatter.as_ref()),
            YAxisSide::Left => self.formatter.as_ref(),
        };
        match fmt {
            Some(f) => Cow::Owned(f.format(row.raw)),
            None => Cow::Owned(format_compact_number(row.raw)),
        }
    }

    /// Returns the compiled draw-primitive complexity (`self.stats.render_complexity`).
    #[inline]
    pub const fn render_complexity(&self) -> usize {
        self.stats.render_complexity
    }

    /// Maps a visible `hit_buckets` index back to its starting raw dataset index.
    #[inline]
    pub fn source_index_for(&self, bucket_idx: usize) -> usize {
        self.stats.source_spans.get(bucket_idx).map_or(bucket_idx, |&(lo, _)| lo)
    }

    /// Maps a visible inclusive bucket range `[lo, hi]` back to its inclusive raw dataset span.
    /// Swaps `lo` and `hi` automatically if `lo > hi`.
    #[inline]
    pub fn source_range_for(&self, lo: usize, hi: usize) -> (usize, usize) {
        let (a, b) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        let start = self.stats.source_spans.get(a).map_or(a, |&(s, _)| s);
        let end = self.stats.source_spans.get(b).map_or(b, |&(_, e)| e);
        (start, end)
    }

    /// Populates [`SceneStats`] in one pass + unstable sort so hover analytics are `O(log N)`.
    /// All-`NaN` buckets store `f64::NAN` in `bucket_totals` and are excluded from sums and ranking.
    /// Guards `sum_abs` and `sum_signed` against `±1e308` overflow so totals remain finite.
    pub(crate) fn finalize_stats(mut self) -> Self {
        let source_spans = std::mem::take(&mut self.stats.source_spans);
        let n = self.hit_buckets.len();
        let mut bucket_totals = Vec::with_capacity(n);
        let mut sorted_desc_totals = Vec::with_capacity(n);
        let mut sum_abs = 0.0_f64;
        let mut sum_signed = 0.0_f64;
        let mut max_abs = 0.0_f64;
        let mut overflowed = false;
        for b in &self.hit_buckets {
            match b.summary_value() {
                Some(t) => {
                    bucket_totals.push(t);
                    sorted_desc_totals.push(t);
                    let a = t.abs();
                    if a > max_abs {
                        max_abs = a;
                    }
                    sum_abs += a;
                    sum_signed += t;
                    if !sum_abs.is_finite() || !sum_signed.is_finite() {
                        overflowed = true;
                    }
                }
                None => {
                    bucket_totals.push(f64::NAN);
                }
            }
        }
        if overflowed && max_abs > 0.0 {
            let (s_abs, s_signed) = scaled_finite_sums(&sorted_desc_totals, max_abs);
            sum_abs = s_abs;
            sum_signed = s_signed;
        }
        sorted_desc_totals.sort_unstable_by(|a, b| b.total_cmp(a));
        let render_complexity = self.ops.len().max(self.hit_buckets.len());
        self.stats = SceneStats {
            sum_abs,
            sum_signed,
            bucket_totals,
            sorted_desc_totals,
            source_spans,
            render_complexity,
        };
        self
    }

    /// Serializes this scene into a standalone XML SVG string.
    pub fn to_svg_string(&self) -> String {
        to_svg_string(self)
    }

    /// Exports this scene's data buckets as an RFC-4180 CSV string.
    pub fn to_csv_string(&self) -> String {
        to_csv_string(self)
    }
}

/// Rich contextual analytics automatically computed for any hovered `HitBucket`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TooltipAnalytics {
    /// Configured `cur_total` value (cur total).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub cur_total: f64,
    /// Configured `rank` value (rank).
    pub rank: usize,
    /// Configured `count` value (count).
    pub count: usize,
    /// Configured `prev_pct` value (prev pct).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub prev_pct: Option<f64>,
    /// Configured `vs_avg_pct` value (vs avg pct).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub vs_avg_pct: Option<f64>,
    /// Configured `share_of_all` value (share of all).
    #[cfg_attr(feature = "serde", serde(default, with = "nan_opt_f64_serde"))]
    pub share_of_all: Option<f64>,
    /// Configured `row_max` value (row max).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub row_max: f64,
    /// Configured `row_sum` value (row sum).
    #[cfg_attr(feature = "serde", serde(with = "nan_f64_serde"))]
    pub row_sum: f64,
}

/// Idle peak/slice callout arrow geometry.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PeakCallout {
    /// Configured `ax` value (ax).
    pub ax: f64,
    /// Configured `ay` value (ay).
    pub ay: f64,
    /// Configured `kx` value (kx).
    pub kx: Option<f64>,
    /// Configured `ky` value (ky).
    pub ky: Option<f64>,
    /// Configured `ex` value (ex).
    pub ex: f64,
    /// Configured `ey` value (ey).
    pub ey: f64,
    /// Configured `tx` value (tx).
    pub tx: f64,
    /// Configured `ty` value (ty).
    pub ty: f64,
    /// Configured `box_w` value (box w).
    pub box_w: f64,
    /// Configured `text` value (text).
    pub text: String,
    /// Configured `color` value (color).
    pub color: String,
}

#[inline]
fn scaled_finite_sums(values: &[f64], max_abs: f64) -> (f64, f64) {
    let mut scaled_abs = 0.0_f64;
    let mut scaled_signed = 0.0_f64;
    for &v in values {
        let s = v / max_abs;
        scaled_abs += s.abs();
        scaled_signed += s;
    }
    let abs_out = (scaled_abs * max_abs).clamp(0.0, f64::MAX);
    let signed_out = (scaled_signed * max_abs).clamp(-f64::MAX, f64::MAX);
    (abs_out, signed_out)
}

pub(crate) fn empty_scene(w: f64, h: f64, hit_mode: HitMode) -> SceneIr {
    SceneIr {
        width: w,
        height: h,
        plot_box: PlotBox { x: 0.0, y: 0.0, w, h },
        ops: Vec::new(),
        gradients: Vec::new(),
        hit_buckets: Vec::new(),
        hit_mode,
        stats: SceneStats::default(),
        formatter: None,
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
}
