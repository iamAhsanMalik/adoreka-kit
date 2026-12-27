//! Internal unified series source adapters, palette cycling, and downsample policy helpers.

#[cfg(any(feature = "cartesian", feature = "polar"))]
use std::borrow::Cow;
#[cfg(any(feature = "cartesian", feature = "polar"))]
use std::sync::Arc;

use crate::data::ChartKind;
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
use crate::data::DownsampleMode;
#[cfg(any(feature = "cartesian", feature = "polar"))]
use crate::data::{DEFAULT_PALETTE, DataPoint, NumericSeriesRef, SeriesKind, YAxisSide};
#[cfg(any(feature = "cartesian", feature = "polar"))]
use crate::math::lttb_downsample_by;

#[cfg(any(feature = "cartesian", feature = "candlestick"))]
use super::ADAPTIVE_AUTO_THRESHOLD;
use super::{HitMode, SceneConfig};

#[cfg(any(feature = "cartesian", feature = "polar"))]
#[derive(Debug, Clone)]
pub(crate) enum SeriesSource<'a> {
    Points(Cow<'a, [DataPoint]>),
    Numeric(NumericSeriesRef<'a>),
    Categorical(crate::data::CategoricalSeriesRef<'a>),
}

#[cfg(any(feature = "cartesian", feature = "polar"))]
impl SeriesSource<'_> {
    #[inline]
    pub fn len(&self) -> usize {
        match self {
            Self::Points(pts) => pts.len(),
            Self::Numeric(num) => num.len(),
            Self::Categorical(cat) => cat.len(),
        }
    }

    #[cfg(feature = "polar")]
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn value_at(&self, i: usize) -> f64 {
        match self {
            Self::Points(pts) => pts.get(i).map_or(f64::NAN, |p| p.value),
            Self::Numeric(num) => num.y().get(i).copied().unwrap_or(f64::NAN),
            Self::Categorical(cat) => cat.values().get(i).copied().unwrap_or(f64::NAN),
        }
    }

    #[inline]
    pub fn point_color(&self, i: usize) -> Option<&str> {
        match self {
            Self::Points(pts) => pts.get(i).and_then(|p| p.color.as_deref()),
            Self::Numeric(_) | Self::Categorical(_) => None,
        }
    }

    #[inline]
    pub fn label_str(&self, i: usize) -> Cow<'_, str> {
        match self {
            Self::Points(pts) => pts.get(i).map_or_else(
                || Cow::Owned((i + 1).to_string()),
                |p| Cow::Borrowed(p.label.as_str()),
            ),
            Self::Categorical(cat) => {
                cat.labels().get(i).map_or_else(|| Cow::Owned((i + 1).to_string()), Cow::Borrowed)
            }
            Self::Numeric(num) => match num.x() {
                Some(xs) => xs
                    .get(i)
                    .map_or_else(|| Cow::Owned((i + 1).to_string()), |v| Cow::Owned(v.to_string())),
                None => Cow::Owned(i.to_string()),
            },
        }
    }
}

#[cfg(any(feature = "cartesian", feature = "polar"))]
pub(crate) struct VisibleSeries<'a> {
    pub name: Arc<str>,
    pub color: Arc<str>,
    pub source: SeriesSource<'a>,
    #[cfg(feature = "cartesian")]
    pub y_axis: YAxisSide,
    #[cfg(feature = "cartesian")]
    pub kind: Option<SeriesKind>,
}

#[cfg(any(feature = "cartesian", feature = "polar"))]
pub(crate) fn palette_color(palette: &[String], idx: usize) -> String {
    if palette.is_empty() {
        DEFAULT_PALETTE[idx % DEFAULT_PALETTE.len()].to_string()
    } else {
        palette[idx % palette.len()].clone()
    }
}

#[cfg(any(feature = "cartesian", feature = "polar"))]
fn maybe_downsample_source(source: SeriesSource<'_>, cap: usize) -> SeriesSource<'_> {
    if cap < 3 || source.len() <= cap {
        return source;
    }
    let idxs = lttb_downsample_by(source.len(), |i| source.value_at(i), cap);
    let pts = idxs
        .into_iter()
        .map(|i| {
            let mut p = DataPoint::new(source.label_str(i).into_owned(), source.value_at(i));
            if let Some(c) = source.point_color(i) {
                p.color = Some(c.to_string());
            }
            p
        })
        .collect();
    SeriesSource::Points(Cow::Owned(pts))
}

#[inline]
pub(super) fn hit_mode_for_kind(kind: ChartKind) -> HitMode {
    match kind {
        ChartKind::Pie | ChartKind::Donut => HitMode::PolarSlice,
        ChartKind::HorizontalBar => HitMode::CartesianY,
        ChartKind::Scatter => HitMode::Cartesian2D,
        ChartKind::Radar => HitMode::PolarRadar,
        ChartKind::RadialBar => HitMode::PolarRing,
        _ => HitMode::CartesianX,
    }
}

#[cfg(any(feature = "cartesian", feature = "polar"))]
// Internal factory packing the unified series metadata fields for Cartesian/polar builders.
#[allow(clippy::too_many_arguments)]
pub(super) fn make_visible<'a>(
    idx: usize,
    name: &str,
    color: Option<&str>,
    y_axis: YAxisSide,
    kind: Option<SeriesKind>,
    source: SeriesSource<'a>,
    palette: &[String],
    lttb_cap: Option<usize>,
) -> VisibleSeries<'a> {
    let color_arc: Arc<str> = match color {
        Some(c) => Arc::from(c),
        None => Arc::from(palette_color(palette, idx)),
    };
    let source = match lttb_cap {
        Some(cap) => maybe_downsample_source(source, cap),
        None => source,
    };
    #[cfg(not(feature = "cartesian"))]
    let _ = (y_axis, kind);
    VisibleSeries {
        name: Arc::from(name),
        color: color_arc,
        source,
        #[cfg(feature = "cartesian")]
        y_axis,
        #[cfg(feature = "cartesian")]
        kind,
    }
}

#[inline]
pub(super) fn sanitize_dimensions(cfg: &SceneConfig) -> (f64, f64) {
    let w = if cfg.width.is_finite() { cfg.width.clamp(120.0, 16_384.0) } else { 560.0 };
    let h = if cfg.height.is_finite() { cfg.height.clamp(60.0, 16_384.0) } else { 240.0 };
    (w, h)
}

#[cfg(any(feature = "cartesian", feature = "candlestick"))]
pub(crate) fn resolve_downsample_cap(
    mode: DownsampleMode,
    max_points: Option<usize>,
    plot_w: f64,
    len: usize,
    chart_supports_auto: bool,
    min_cap: usize,
) -> Option<usize> {
    match mode {
        DownsampleMode::None => None,
        DownsampleMode::Auto => {
            if !chart_supports_auto {
                return None;
            }
            if let Some(cap) = max_points {
                (cap >= min_cap && len > cap).then_some(cap)
            } else if len > ADAPTIVE_AUTO_THRESHOLD {
                let adaptive = (plot_w * 2.0).round().clamp(512.0, 2048.0) as usize;
                (len > adaptive).then_some(adaptive)
            } else {
                None
            }
        }
        DownsampleMode::Adaptive => {
            if !chart_supports_auto {
                return None;
            }
            if let Some(cap) = max_points {
                (cap >= min_cap && len > cap).then_some(cap)
            } else {
                let adaptive = (plot_w * 2.0).round().clamp(256.0, 2048.0) as usize;
                (len > adaptive).then_some(adaptive)
            }
        }
        DownsampleMode::Lttb => {
            let cap =
                max_points.unwrap_or_else(|| (plot_w * 2.0).round().clamp(256.0, 2048.0) as usize);
            (cap >= min_cap && len > cap).then_some(cap)
        }
    }
}
