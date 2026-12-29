//! Shared computed Cartesian geometry and scale accessor context.

use crate::data::YAxisSide;
use crate::math::WaterfallStep;

use super::super::super::{Scale, SceneConfig, VisibleSeries, format_opt};

/// Shared computed geometry and scales passed into `bars::render_bars` and
/// `lines::render_lines_areas_scatter`.
pub(in super::super) struct CartesianCtx<'a> {
    pub cfg: &'a SceneConfig,
    pub visible: &'a [VisibleSeries<'a>],
    pub n: usize,
    pub pad_t: f64,
    pub plot_h: f64,
    pub bar_slot_w: f64,
    pub is_spark: bool,
    pub is_expanded: bool,
    pub is_stacked_area: bool,
    pub is_stacked_bar: bool,
    pub is_diverging: bool,
    pub is_waterfall: bool,
    pub is_log_y: bool,
    pub is_log_y2: bool,
    pub has_left_axis: bool,
    pub has_right_axis: bool,
    pub y_scale: Scale,
    pub y_min: f64,
    pub y2_scale: Option<Scale>,
    pub x_scale: Scale,
    pub sorted_x: Option<Vec<f64>>,
    pub pos_totals: Vec<f64>,
    pub waterfall_steps: Vec<WaterfallStep>,
    pub any_finite: Vec<bool>,
    pub order: Option<Vec<usize>>,
    pub base_offset: usize,
    pub joined_labels: Vec<String>,
    /// Flat row-major matrix of length `visible.len() * joined_labels.len()` (`si * raw_n + col`).
    pub joined_matrix: Vec<f64>,
    pub joined_stride: usize,
    pub label_series_idx: usize,
}

impl CartesianCtx<'_> {
    #[inline]
    pub fn raw_index(&self, pos: usize) -> usize {
        match &self.order {
            Some(ord) => ord[pos],
            None => self.base_offset + pos,
        }
    }

    #[inline]
    pub fn value_at(&self, si: usize, pos: usize) -> f64 {
        let raw_i = self.raw_index(pos);
        if self.joined_stride > 0 {
            self.joined_matrix[si * self.joined_stride + raw_i]
        } else {
            self.visible[si].source.value_at(raw_i)
        }
    }

    #[inline]
    pub fn label_at(&self, pos: usize) -> String {
        let raw_i = self.raw_index(pos);
        if self.joined_stride > 0 {
            self.joined_labels[raw_i].clone()
        } else {
            self.visible
                .get(self.label_series_idx)
                .or_else(|| self.visible.first())
                .map_or_else(|| (raw_i + 1).to_string(), |s| s.source.label_str(raw_i).into_owned())
        }
    }

    #[inline]
    pub fn x_at(&self, pos: usize) -> f64 {
        match &self.sorted_x {
            Some(xs) => self.x_scale.map(xs[pos]),
            None => self.x_scale.map(pos as f64),
        }
    }

    #[inline]
    pub fn y_at(&self, v: f64) -> f64 {
        self.y_scale.map(v)
    }

    #[inline]
    pub fn y_at_side(&self, side: YAxisSide, v: f64) -> f64 {
        if side == YAxisSide::Right
            && let Some(ref y2s) = self.y2_scale
        {
            y2s.map(v)
        } else {
            self.y_scale.map(v)
        }
    }

    #[inline]
    pub fn fmt_for_side(&self, side: YAxisSide, v: f64) -> String {
        if side == YAxisSide::Right && self.has_right_axis {
            format_opt(self.cfg.y2_formatter.as_ref(), v)
        } else {
            format_opt(self.cfg.y_formatter.as_ref(), v)
        }
    }
}
