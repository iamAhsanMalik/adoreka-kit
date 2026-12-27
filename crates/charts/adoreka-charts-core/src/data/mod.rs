//! Core data models and configuration enums for `adoreka-charts-core`.
//!
//! # Invalid-input contract
//!
//! Non-finite floats (`NaN`, `±Infinity`) are sanitized at render time rather than panicking:
//! line and area builders break segments on `NaN` gaps, bar/polar builders treat non-finite
//! values as `0.0`, and [`format_number`] returns `"0"`. Columnar constructors
//! ([`NumericSeries::try_with_x`], [`CategoricalSeries::try_new`], [`NumericSeriesRef::try_new`],
//! [`CategoricalSeriesRef::try_new`]) validate matching column lengths explicitly and return
//! `Result<_, ColumnarError>`.

mod columnar;
#[cfg(test)]
mod tests;
mod types;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use columnar::{
    CategoricalSeries, CategoricalSeriesRef, ChartData, ColumnarError, LabelSlice, NumericSeries,
    NumericSeriesRef,
};
pub use types::{Candle, ChartSeries, DEFAULT_PALETTE, DataPoint, format_number};

/// Supported chart visualization kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum ChartKind {
    /// `Area` variant.
    #[default]
    Area,
    /// `StackedArea` variant.
    StackedArea,
    /// `StackedAreaExpanded` variant.
    StackedAreaExpanded,
    /// `Line` variant.
    Line,
    /// `Bar` variant.
    Bar,
    /// `StackedBar` variant.
    StackedBar,
    /// `HorizontalBar` variant.
    HorizontalBar,
    /// `DivergingBar` variant.
    DivergingBar,
    /// `Pie` variant.
    Pie,
    /// `Donut` variant.
    Donut,
    /// `Radar` variant.
    Radar,
    /// `RadialBar` variant.
    RadialBar,
    /// `Scatter` variant.
    Scatter,
    /// `Sparkline` variant.
    Sparkline,
    /// `Candlestick` variant.
    Candlestick,
    /// `Waterfall` variant.
    Waterfall,
}

impl ChartKind {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Area => "area",
            Self::StackedArea => "stacked-area",
            Self::StackedAreaExpanded => "stacked-area-expanded",
            Self::Line => "line",
            Self::Bar => "bar",
            Self::StackedBar => "stacked-bar",
            Self::HorizontalBar => "horizontal-bar",
            Self::DivergingBar => "diverging-bar",
            Self::Pie => "pie",
            Self::Donut => "donut",
            Self::Radar => "radar",
            Self::RadialBar => "radial-bar",
            Self::Scatter => "scatter",
            Self::Sparkline => "sparkline",
            Self::Candlestick => "candlestick",
            Self::Waterfall => "waterfall",
        }
    }
}

/// Per-series mark override enabling composed multi-geometry Cartesian charts
/// (e.g. `Bar` + `Line` + `Scatter` sharing one coordinate frame and optional dual Y-axis).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum SeriesKind {
    /// Connected line stroke.
    Line,
    /// Gradient-filled area band with top line stroke.
    Area,
    /// Vertical column bar anchored at zero / baseline.
    Bar,
    /// Discrete scatter marker dots.
    Scatter,
}

impl SeriesKind {
    /// Stable kebab-case identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Area => "area",
            Self::Bar => "bar",
            Self::Scatter => "scatter",
        }
    }
}

/// Visual rendering style for [`ChartKind::Candlestick`] charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum CandleStyle {
    /// Traditional filled candlestick bodies with high/low wicks (default).
    #[default]
    Candlestick,
    /// Open-High-Low-Close (OHLC) bar: vertical high–low stem with left open tick and right close tick.
    OhlcBar,
}

impl CandleStyle {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Candlestick => "candlestick",
            Self::OhlcBar => "ohlc-bar",
        }
    }
}

/// Curve interpolation strategy for Line and Area charts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum CurveKind {
    /// Fritsch–Butland monotone cubic Hermite spline (never overshoots extrema).
    #[default]
    Monotone,
    /// Straight line segments.
    Linear,
    /// Midpoint staircase interpolation (vertical transition placed halfway between adjacent X
    /// coordinates, matching `math::build_curve_path` and `math::build_area_band_path`).
    Step,
}

impl CurveKind {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Monotone => "monotone",
            Self::Linear => "linear",
            Self::Step => "step",
        }
    }
}

/// Rendering backend selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum RendererMode {
    /// Automatically selects SVG below `canvas_threshold` and HTML5 `Canvas2D` above on `wasm32`.
    #[default]
    Auto,
    /// Pure inline SVG (works across Web, Desktop, Mobile, Blitz Native & SSR).
    Svg,
    /// `HiDPI` HTML5 `<canvas>` 2D on `wasm32` (falls back to SVG on Desktop/SSR/Blitz).
    Canvas,
}

/// Tooltip presentation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum TooltipMode {
    /// `Cursor` variant.
    #[default]
    Cursor,
    /// `Pinned` variant.
    Pinned,
    /// `Inline` variant.
    Inline,
    /// `Off` variant.
    Off,
}

impl TooltipMode {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::Pinned => "pinned",
            Self::Inline => "inline",
            Self::Off => "off",
        }
    }
}

/// Indicator marker style inside `chart::Tooltip`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum TooltipIndicator {
    /// `Dot` variant.
    #[default]
    Dot,
    /// `Line` variant.
    Line,
    /// `Dashed` variant.
    Dashed,
}

impl TooltipIndicator {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dot => "dot",
            Self::Line => "line",
            Self::Dashed => "dashed",
        }
    }
}

/// Data-reduction strategy applied when `SceneConfig::max_points` is set or datasets exceed
/// the adaptive threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum DownsampleMode {
    /// Chart-aware default: applies LTTB to continuous line/area/sparkline and OHLC aggregation
    /// to `Candlestick` when `max_points` is set. When `max_points` is `None` and the dataset
    /// exceeds `ADAPTIVE_AUTO_THRESHOLD` (4,000), applies an adaptive plot-width cap
    /// (`(plot_w * 2.0).round().clamp(512.0, 2048.0)`). Preserves normal <=4,000 charts at
    /// full resolution and keeps bars/scatter/polar un-downsampled.
    #[default]
    Auto,
    /// Always applies a plot-width adaptive cap (`(plot_w * 2.0).round().clamp(256.0, 2048.0)`)
    /// on continuous/candlestick charts unless `max_points` is explicitly set.
    Adaptive,
    /// Forces LTTB downsampling even on categorical/scatter/polar charts when `max_points` is
    /// set (or adaptive cap when `None`).
    Lttb,
    /// Disables all downsampling (guaranteed full resolution).
    None,
}

/// Vertical axis assignment for dual Y-axis Cartesian charts (`Left` primary or `Right` secondary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum YAxisSide {
    /// `Left` variant.
    #[default]
    Left,
    /// `Right` variant.
    Right,
}
