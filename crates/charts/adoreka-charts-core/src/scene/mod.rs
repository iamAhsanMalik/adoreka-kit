//! Unified Scene Intermediate Representation (`SceneIr`) facade.
//!
//! Compiles [`ChartData`] (`ChartSeries`, zero-copy [`NumericSeriesRef`], `CategoricalSeries`,
//! or OHLC [`Candle`] slices) into a renderer-agnostic [`SceneIr`] with typed [`Paint`] tokens,
//! first-class [`Scale`] math, dual Y-axes, brush-before-LTTB slicing, reference overlays,
//! standalone SVG/CSV export, `O(log N)` hit-testing, and precomputed tooltip analytics.

mod analytics;
mod anchor;
#[cfg(feature = "candlestick")]
mod candlestick;
#[cfg(feature = "cartesian")]
mod cartesian;
mod config;
pub mod export;
mod format;
mod ir;
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
mod layout;
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
mod overlays;
#[cfg(feature = "polar")]
mod polar;
pub mod scale;
mod source;
mod time;

#[cfg(any(feature = "cartesian", feature = "polar"))]
use std::borrow::Cow;
use std::collections::BTreeSet;

pub use analytics::{
    compute_peak_callout, compute_tooltip_analytics, hit_test_scene, hit_test_scene_index,
};
pub use anchor::{BrushAnchor, capture_brush_anchor, resolve_brush_anchor, resolve_brush_labels};
pub use config::{JoinDuplicatePolicy, SceneConfig};
pub use export::{to_csv_string, to_svg_string, to_svg_string_with_prefix};
#[cfg(any(feature = "cartesian", feature = "polar", feature = "candlestick"))]
pub(crate) use format::format_opt;
pub use format::{ValueFormatter, format_compact_number};
pub(crate) use ir::empty_scene;
pub use ir::{
    ADAPTIVE_AUTO_THRESHOLD, HitBucket, HitMode, LinearGradientDef, Paint, PeakCallout, PlotBox,
    SceneIr, SceneOp, SceneStats, SceneWarning, TextAlign, TextKind, TooltipAnalytics, TooltipRow,
    should_use_canvas,
};
pub use scale::{
    ReferenceAxis, ReferenceBand, ReferenceLine, Scale, ScaleDomain, XScaleKind, YScaleKind,
    log_ticks,
};
#[cfg(any(feature = "cartesian", feature = "polar"))]
use source::make_visible;
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
pub(crate) use source::resolve_downsample_cap;
#[cfg(any(feature = "cartesian", feature = "polar"))]
pub(crate) use source::{SeriesSource, VisibleSeries, palette_color};
use source::{hit_mode_for_kind, sanitize_dimensions};
pub use time::{format_timestamp_ms, parse_timestamp_ms, time_ticks};

#[cfg(any(feature = "cartesian", feature = "polar"))]
use crate::data::DownsampleMode;
use crate::data::{Candle, ChartData, ChartKind, ChartSeries, NumericSeriesRef};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Compiles unified [`ChartData`] (`Series`, zero-copy `Numeric`, `Categorical`, or `Candles`)
/// and [`SceneConfig`] into a renderer-agnostic [`SceneIr`].
///
/// Direct `Numeric` and `Categorical` paths avoid per-point `String` allocations entirely.
#[must_use]
pub fn build_chart_scene_data(
    data: ChartData<'_>,
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
) -> SceneIr {
    let (w, h) = sanitize_dimensions(cfg);

    if let ChartData::Candles(candles) = data {
        if cfg.kind != ChartKind::Candlestick {
            return empty_scene(w, h, hit_mode_for_kind(cfg.kind)).finalize_stats();
        }
        #[cfg(feature = "candlestick")]
        {
            return candlestick::build_candlestick_scene(candles, &[], hidden_series, w, h, cfg)
                .finalize_stats();
        }
        #[cfg(not(feature = "candlestick"))]
        {
            let _ = candles;
            return empty_scene(w, h, HitMode::CartesianX).finalize_stats();
        }
    }

    if cfg.kind == ChartKind::Candlestick {
        return empty_scene(w, h, HitMode::CartesianX).finalize_stats();
    }

    #[cfg(not(any(feature = "cartesian", feature = "polar")))]
    {
        let _ = (data, hidden_series);
        return empty_scene(w, h, hit_mode_for_kind(cfg.kind)).finalize_stats();
    }

    #[cfg(any(feature = "cartesian", feature = "polar"))]
    {
        let is_cartesian_x = !matches!(
            cfg.kind,
            ChartKind::Pie | ChartKind::Donut | ChartKind::Radar | ChartKind::RadialBar
        );
        let lttb_cap = if !is_cartesian_x && cfg.downsample_mode == DownsampleMode::Lttb {
            Some(cfg.max_points.unwrap_or_else(|| {
                ((w - 64.0).max(40.0) * 2.0).round().clamp(256.0, 2048.0) as usize
            }))
            .filter(|&c| c >= 3)
        } else {
            None
        };
        let visible: Vec<VisibleSeries<'_>> = match data {
            ChartData::Series(series) => series
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden_series.contains(&s.name))
                .map(|(idx, s)| {
                    make_visible(
                        idx,
                        &s.name,
                        s.color.as_deref(),
                        s.y_axis,
                        s.kind,
                        SeriesSource::Points(Cow::Borrowed(s.points.as_slice())),
                        &cfg.palette,
                        lttb_cap,
                    )
                })
                .collect(),
            ChartData::Numeric(series) => series
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden_series.contains(s.name()))
                .map(|(idx, s)| {
                    make_visible(
                        idx,
                        s.name(),
                        s.color(),
                        s.y_axis(),
                        None,
                        SeriesSource::Numeric(*s),
                        &cfg.palette,
                        lttb_cap,
                    )
                })
                .collect(),
            ChartData::NumericOwned(series) => series
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden_series.contains(s.name()))
                .map(|(idx, s)| {
                    make_visible(
                        idx,
                        s.name(),
                        s.color(),
                        s.y_axis(),
                        None,
                        SeriesSource::Numeric(s.as_ref()),
                        &cfg.palette,
                        lttb_cap,
                    )
                })
                .collect(),
            ChartData::Categorical(series) => series
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden_series.contains(s.name()))
                .map(|(idx, s)| {
                    make_visible(
                        idx,
                        s.name(),
                        s.color(),
                        s.y_axis(),
                        None,
                        SeriesSource::Categorical(*s),
                        &cfg.palette,
                        lttb_cap,
                    )
                })
                .collect(),
            ChartData::CategoricalOwned(series) => series
                .iter()
                .enumerate()
                .filter(|(_, s)| !hidden_series.contains(s.name()))
                .map(|(idx, s)| {
                    make_visible(
                        idx,
                        s.name(),
                        s.color(),
                        s.y_axis(),
                        None,
                        SeriesSource::Categorical(s.as_ref()),
                        &cfg.palette,
                        lttb_cap,
                    )
                })
                .collect(),
            ChartData::Candles(_) => return empty_scene(w, h, hit_mode_for_kind(cfg.kind)),
        };

        let scene = match cfg.kind {
            ChartKind::Pie | ChartKind::Donut => {
                #[cfg(feature = "polar")]
                {
                    polar::build_pie_donut_scene(&visible, w, h, cfg)
                }
                #[cfg(not(feature = "polar"))]
                {
                    let _ = &visible;
                    empty_scene(w, h, HitMode::PolarSlice)
                }
            }
            ChartKind::HorizontalBar => {
                #[cfg(feature = "cartesian")]
                {
                    cartesian::build_horizontal_bar_scene(&visible, w, h, cfg)
                }
                #[cfg(not(feature = "cartesian"))]
                {
                    let _ = &visible;
                    empty_scene(w, h, HitMode::CartesianY)
                }
            }
            ChartKind::Radar => {
                #[cfg(feature = "polar")]
                {
                    polar::build_radar_scene(&visible, w, h, cfg)
                }
                #[cfg(not(feature = "polar"))]
                {
                    let _ = &visible;
                    empty_scene(w, h, HitMode::PolarRadar)
                }
            }
            ChartKind::RadialBar => {
                #[cfg(feature = "polar")]
                {
                    polar::build_radial_bar_scene(&visible, w, h, cfg)
                }
                #[cfg(not(feature = "polar"))]
                {
                    let _ = &visible;
                    empty_scene(w, h, HitMode::PolarRing)
                }
            }
            ChartKind::Candlestick => empty_scene(w, h, HitMode::CartesianX),
            _ => {
                #[cfg(feature = "cartesian")]
                {
                    cartesian::build_cartesian_scene(&visible, w, h, cfg)
                }
                #[cfg(not(feature = "cartesian"))]
                {
                    let _ = &visible;
                    empty_scene(w, h, HitMode::CartesianX)
                }
            }
        };
        scene.finalize_stats()
    }
}

/// Zero-copy convenience entry point compiling [`NumericSeriesRef`] slices directly without
/// per-point `String` allocations.
#[must_use]
pub fn build_chart_scene_numeric(
    series: &[NumericSeriesRef<'_>],
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
) -> SceneIr {
    build_chart_scene_data(ChartData::Numeric(series), hidden_series, cfg)
}

/// Compiles chart series or candlestick data and options into a renderer-agnostic [`SceneIr`].
/// Delegates directly to [`build_chart_scene_data`].
#[must_use]
pub fn build_chart_scene(
    series: &[ChartSeries],
    candles: &[Candle],
    hidden_series: &BTreeSet<String>,
    cfg: &SceneConfig,
) -> SceneIr {
    if cfg.kind == ChartKind::Candlestick {
        let w = if cfg.width.is_finite() { cfg.width.max(120.0) } else { 560.0 };
        let h = if cfg.height.is_finite() { cfg.height.max(60.0) } else { 240.0 };
        #[cfg(feature = "candlestick")]
        {
            candlestick::build_candlestick_scene(candles, series, hidden_series, w, h, cfg)
                .finalize_stats()
        }
        #[cfg(not(feature = "candlestick"))]
        {
            let _ = (candles, series, hidden_series);
            empty_scene(w, h, HitMode::CartesianX).finalize_stats()
        }
    } else {
        build_chart_scene_data(ChartData::Series(series), hidden_series, cfg)
    }
}
