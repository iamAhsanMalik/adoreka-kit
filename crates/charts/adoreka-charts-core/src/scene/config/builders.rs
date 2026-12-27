//! Fluent builder methods and formatting helpers for [`SceneConfig`].

use crate::data::{CandleStyle, ChartKind, CurveKind, DownsampleMode};

use super::super::format::{ValueFormatter, format_opt};
use super::super::scale::{ReferenceBand, ReferenceLine, ScaleDomain, XScaleKind, YScaleKind};
use super::{JoinDuplicatePolicy, SceneConfig};

impl SceneConfig {
    /// Creates a new [`SceneConfig`] with defaults for the given [`ChartKind`].
    #[must_use]
    pub fn new(kind: ChartKind) -> Self {
        Self::default().with_kind(kind)
    }

    /// Returns or computes `with_kind`.
    #[must_use]
    pub fn with_kind(mut self, kind: ChartKind) -> Self {
        self.kind = kind;
        self
    }

    /// Returns or computes `with_curve`.
    #[must_use]
    pub fn with_curve(mut self, curve: CurveKind) -> Self {
        self.curve = curve;
        self
    }

    /// Returns or computes `with_size`.
    #[must_use]
    pub fn with_size(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Returns or computes `with_show_grid`.
    #[must_use]
    pub fn with_show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Returns or computes `with_show_axes`.
    #[must_use]
    pub fn with_show_axes(mut self, show: bool) -> Self {
        self.show_axes = show;
        self
    }

    /// Returns or computes `with_show_labels`.
    #[must_use]
    pub fn with_show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Returns or computes `with_show_dots`.
    #[must_use]
    pub fn with_show_dots(mut self, show: bool) -> Self {
        self.show_dots = show;
        self
    }

    /// Returns or computes `with_inner_radius`.
    #[must_use]
    pub fn with_inner_radius(mut self, ratio: f64) -> Self {
        self.inner_radius = ratio;
        self
    }

    /// Returns or computes `with_center_label`.
    #[must_use]
    pub fn with_center_label(mut self, label: impl Into<String>) -> Self {
        self.center_label = label.into();
        self
    }

    /// Returns or computes `with_center_sublabel`.
    #[must_use]
    pub fn with_center_sublabel(mut self, sublabel: impl Into<String>) -> Self {
        self.center_sublabel = sublabel.into();
        self
    }

    /// Returns or computes `with_radial_semi`.
    #[must_use]
    pub fn with_radial_semi(mut self, semi: bool) -> Self {
        self.radial_semi = semi;
        self
    }

    /// Returns or computes `with_max_points`.
    #[must_use]
    pub fn with_max_points(mut self, max_points: impl Into<Option<usize>>) -> Self {
        self.max_points = max_points.into();
        self
    }

    /// Returns or computes `with_downsample_mode`.
    #[must_use]
    pub fn with_downsample_mode(mut self, mode: DownsampleMode) -> Self {
        self.downsample_mode = mode;
        self
    }

    /// Returns or computes `with_palette`.
    #[must_use]
    pub fn with_palette(mut self, palette: Vec<String>) -> Self {
        self.palette = palette;
        self
    }

    /// Returns or computes `with_brush_range`.
    #[must_use]
    pub fn with_brush_range(mut self, range: impl Into<Option<(usize, usize)>>) -> Self {
        self.brush_range = range.into();
        self
    }

    /// Returns or computes `with_x_scale`.
    #[must_use]
    pub fn with_x_scale(mut self, scale: XScaleKind) -> Self {
        self.x_scale = scale;
        self
    }

    /// Returns or computes `with_x_domain`.
    #[must_use]
    pub fn with_x_domain(mut self, domain: ScaleDomain) -> Self {
        self.x_domain = domain;
        self
    }

    /// Returns or computes `with_x_formatter`.
    #[must_use]
    pub fn with_x_formatter(mut self, formatter: impl Into<Option<ValueFormatter>>) -> Self {
        self.x_formatter = formatter.into();
        self
    }

    /// Returns or computes `with_y_scale`.
    #[must_use]
    pub fn with_y_scale(mut self, scale: YScaleKind) -> Self {
        self.y_scale = scale;
        self
    }

    /// Returns or computes `with_y_domain`.
    #[must_use]
    pub fn with_y_domain(mut self, domain: ScaleDomain) -> Self {
        self.y_domain = domain;
        self
    }

    /// Returns or computes `with_y_tick_count`.
    #[must_use]
    pub fn with_y_tick_count(mut self, count: usize) -> Self {
        self.y_tick_count = count.clamp(2, 12);
        self
    }

    /// Returns or computes `with_y_formatter`.
    #[must_use]
    pub fn with_y_formatter(mut self, formatter: impl Into<Option<ValueFormatter>>) -> Self {
        self.y_formatter = formatter.into();
        self
    }

    /// Returns or computes `with_y2_scale`.
    #[must_use]
    pub fn with_y2_scale(mut self, scale: YScaleKind) -> Self {
        self.y2_scale = scale;
        self
    }

    /// Returns or computes `with_y2_domain`.
    #[must_use]
    pub fn with_y2_domain(mut self, domain: ScaleDomain) -> Self {
        self.y2_domain = domain;
        self
    }

    /// Returns or computes `with_y2_formatter`.
    #[must_use]
    pub fn with_y2_formatter(mut self, formatter: impl Into<Option<ValueFormatter>>) -> Self {
        self.y2_formatter = formatter.into();
        self
    }

    /// Returns or computes `with_reference_lines`.
    #[must_use]
    pub fn with_reference_lines(mut self, lines: Vec<ReferenceLine>) -> Self {
        self.reference_lines = lines;
        self
    }

    /// Returns or computes `with_reference_bands`.
    #[must_use]
    pub fn with_reference_bands(mut self, bands: Vec<ReferenceBand>) -> Self {
        self.reference_bands = bands;
        self
    }

    /// Sets an optional title displayed below the X-axis.
    #[must_use]
    pub fn with_x_axis_title(mut self, title: impl Into<String>) -> Self {
        self.x_axis_title = Some(title.into());
        self
    }

    /// Sets an optional title displayed above the primary (left) Y-axis.
    #[must_use]
    pub fn with_y_axis_title(mut self, title: impl Into<String>) -> Self {
        self.y_axis_title = Some(title.into());
        self
    }

    /// Sets an optional title displayed above the secondary (right) Y-axis.
    #[must_use]
    pub fn with_y2_axis_title(mut self, title: impl Into<String>) -> Self {
        self.y2_axis_title = Some(title.into());
        self
    }

    /// Returns or computes `with_join_by_label`.
    #[must_use]
    pub fn with_join_by_label(mut self, join: bool) -> Self {
        self.join_by_label = join;
        self
    }

    /// Returns or computes `with_join_duplicate_policy`.
    #[must_use]
    pub fn with_join_duplicate_policy(mut self, policy: JoinDuplicatePolicy) -> Self {
        self.join_duplicate_policy = policy;
        self
    }

    /// Returns or computes `with_candle_style`.
    #[must_use]
    pub fn with_candle_style(mut self, style: CandleStyle) -> Self {
        self.candle_style = style;
        self
    }

    /// Returns or computes `with_candle_volumes`.
    #[must_use]
    pub fn with_candle_volumes(mut self, volumes: Vec<f64>) -> Self {
        self.candle_volumes = volumes;
        self
    }

    /// Returns or computes `with_waterfall_totals`.
    #[must_use]
    pub fn with_waterfall_totals(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.waterfall_totals = indices.into_iter().collect();
        self
    }

    /// Formats a value using `y_formatter`, falling back to `format_compact_number`.
    #[inline]
    pub fn format_y(&self, v: f64) -> String {
        format_opt(self.y_formatter.as_ref(), v)
    }

    /// Formats a value using `y2_formatter`, falling back to `format_compact_number`.
    #[inline]
    pub fn format_y2(&self, v: f64) -> String {
        format_opt(self.y2_formatter.as_ref(), v)
    }

    /// Returns the sanitized Y-axis tick target clamped to `2..=12`.
    #[inline]
    pub const fn effective_y_ticks(&self) -> usize {
        if self.y_tick_count < 2 {
            2
        } else if self.y_tick_count > 12 {
            12
        } else {
            self.y_tick_count
        }
    }
}
