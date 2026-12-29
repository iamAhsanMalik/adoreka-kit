//! Builder configuration (`SceneConfig`) passed into chart scene compilers.

mod builders;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use std::collections::BTreeSet;

use crate::data::{CandleStyle, ChartKind, CurveKind, DEFAULT_PALETTE, DownsampleMode};

use super::format::ValueFormatter;
use super::scale::{ReferenceBand, ReferenceLine, ScaleDomain, XScaleKind, YScaleKind};

/// Resolution strategy when `join_by_label` encounters duplicate labels within the same series.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum JoinDuplicatePolicy {
    /// Keep the last value encountered for a duplicate label (default).
    #[default]
    Last,
    /// Keep the first value encountered for a duplicate label.
    First,
    /// Sum all finite values for a duplicate label (`NaN` if none are finite).
    Sum,
    /// Average all finite values for a duplicate label (`NaN` if none are finite).
    Mean,
}

/// Configuration passed into chart scene builders.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct SceneConfig {
    /// Chart visualization kind.
    pub kind: ChartKind,
    /// Line/area interpolation curve mode.
    pub curve: CurveKind,
    /// Logical SVG/Canvas width in user units.
    pub width: f64,
    /// Logical SVG/Canvas height in user units.
    pub height: f64,
    /// Whether to draw gridlines.
    pub show_grid: bool,
    /// Whether to draw axis tick labels.
    pub show_axes: bool,
    /// Whether to draw value labels on marks.
    pub show_labels: bool,
    /// Whether to draw marker dots on line/area charts.
    pub show_dots: bool,
    /// Donut inner radius ratio (`0.25..=0.85`).
    pub inner_radius: f64,
    /// Optional KPI center label for Donut/RadialBar.
    pub center_label: String,
    /// Optional KPI center sublabel for Donut/RadialBar.
    pub center_sublabel: String,
    /// Whether `RadialBar` uses a semi-circular arc.
    pub radial_semi: bool,
    /// Explicit point/candle cap for downsampling (`None` uses `downsample_mode` defaults).
    pub max_points: Option<usize>,
    /// Data-reduction strategy used when `max_points` is set or datasets exceed the adaptive cap.
    pub downsample_mode: DownsampleMode,
    /// Color palette cycled across series/slices.
    pub palette: Vec<String>,
    /// X-axis scaling mode (`Category`, `Linear`, or `Time`).
    pub x_scale: XScaleKind,
    /// Optional explicit X-axis domain bounds (`min` and/or `max`, used with `Linear` or `Time`).
    pub x_domain: ScaleDomain,
    /// Optional custom formatter for continuous X-axis ticks (`Linear` or `Time`).
    /// Skipped during serde serialization because custom formatters may wrap closures.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub x_formatter: Option<ValueFormatter>,
    /// Optional inclusive bucket index window `(start, end)` in full sorted dataset space
    /// for interactive brush/zoom (sliced BEFORE `max_points` LTTB/OHLC downsampling).
    pub brush_range: Option<(usize, usize)>,
    /// Primary (left) Y-axis scaling mode (`Linear` or `Log`).
    pub y_scale: YScaleKind,
    /// Optional explicit primary (left) Y-axis domain bounds (`min` and/or `max`).
    pub y_domain: ScaleDomain,
    /// Target number of Y-axis ticks (clamped to `2..=12`; defaults to `4`).
    pub y_tick_count: usize,
    /// Optional custom formatter callback for primary (left) axis ticks, labels, tooltips, and callouts.
    /// Skipped during serde serialization because custom formatters may wrap closures.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub y_formatter: Option<ValueFormatter>,
    /// Secondary (right) Y-axis scaling mode (`Linear` or `Log`) used when any series sets `YAxisSide::Right`.
    pub y2_scale: YScaleKind,
    /// Optional explicit secondary (right) Y-axis domain bounds (`min` and/or `max`).
    pub y2_domain: ScaleDomain,
    /// Optional custom formatter callback for secondary (right) Y-axis ticks & tooltip rows.
    /// Skipped during serde serialization because custom formatters may wrap closures.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub y2_formatter: Option<ValueFormatter>,
    /// Optional title rendered below the X-axis.
    pub x_axis_title: Option<String>,
    /// Optional title rendered above the primary (left) Y-axis.
    pub y_axis_title: Option<String>,
    /// Optional title rendered above the secondary (right) Y-axis.
    pub y2_axis_title: Option<String>,
    /// Threshold reference lines drawn across the Cartesian plot area.
    pub reference_lines: Vec<ReferenceLine>,
    /// Shaded target zones drawn across the Cartesian plot area.
    pub reference_bands: Vec<ReferenceBand>,
    /// When `true`, aligns multiple series by label (union of labels) instead of raw index.
    pub join_by_label: bool,
    /// Policy for resolving duplicate labels within a single series when `join_by_label` is enabled.
    pub join_duplicate_policy: JoinDuplicatePolicy,
    /// Visual rendering style for [`ChartKind::Candlestick`] (`Candlestick` or `OhlcBar`).
    pub candle_style: CandleStyle,
    /// Optional per-candle volume values rendered in a synchronized lower volume pane.
    #[cfg_attr(feature = "serde", serde(with = "super::ir::nan_vec_serde"))]
    pub candle_volumes: Vec<f64>,
    /// Zero-based bucket indices in [`ChartKind::Waterfall`] that render as subtotal/total bars
    /// anchored at `0.0` up to the running cumulative total.
    pub waterfall_totals: BTreeSet<usize>,
}

impl Default for SceneConfig {
    fn default() -> Self {
        Self {
            kind: ChartKind::Area,
            curve: CurveKind::Monotone,
            width: 560.0,
            height: 240.0,
            show_grid: true,
            show_axes: true,
            show_labels: true,
            show_dots: false,
            inner_radius: 0.62,
            center_label: String::new(),
            center_sublabel: String::new(),
            radial_semi: true,
            max_points: None,
            downsample_mode: DownsampleMode::Auto,
            palette: DEFAULT_PALETTE.iter().map(|s| (*s).to_string()).collect(),
            x_scale: XScaleKind::Category,
            x_domain: ScaleDomain::auto(),
            x_formatter: None,
            brush_range: None,
            y_scale: YScaleKind::Linear,
            y_domain: ScaleDomain::auto(),
            y_tick_count: 4,
            y_formatter: None,
            y2_scale: YScaleKind::Linear,
            y2_domain: ScaleDomain::auto(),
            y2_formatter: None,
            x_axis_title: None,
            y_axis_title: None,
            y2_axis_title: None,
            reference_lines: Vec::new(),
            reference_bands: Vec::new(),
            join_by_label: false,
            join_duplicate_policy: JoinDuplicatePolicy::Last,
            candle_style: CandleStyle::Candlestick,
            candle_volumes: Vec::new(),
            waterfall_totals: BTreeSet::new(),
        }
    }
}
