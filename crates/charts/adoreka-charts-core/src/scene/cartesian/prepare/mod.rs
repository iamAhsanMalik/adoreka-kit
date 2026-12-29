//! Shared preparation logic for Cartesian scenes: dense flat-matrix label joining,
//! zero-allocation numeric X parsing/sorting, brush-before-LTTB slicing, dual Y-axis domain
//! computation, and slot layout.

mod brush;
mod ctx;
mod join;
mod scales;

use crate::data::{ChartKind, YAxisSide};
use crate::math::compute_waterfall_steps;

use super::super::layout::{build_x_scale_and_slot, resolve_continuous_x};
use super::super::overlays::estimate_axis_pad;
use super::super::{
    Scale, SceneConfig, SceneWarning, SeriesSource, VisibleSeries, YScaleKind, format_opt,
};
use brush::{BrushInput, BrushedOrder, apply_brush_and_lttb};
pub(super) use ctx::CartesianCtx;
use join::{JoinedSeries, prepare_series_join};
use scales::{YAxisInputs, compute_y_axes_and_ticks};

pub(super) struct PreparedCartesian<'a> {
    pub ctx: CartesianCtx<'a>,
    pub pad_l: f64,
    pub plot_w: f64,
    pub ticks: Vec<f64>,
    pub y2_pair: Option<(Scale, Vec<f64>)>,
    pub source_spans: Vec<(usize, usize)>,
    pub warnings: Vec<SceneWarning>,
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(super) fn prepare_cartesian<'a>(
    visible: &'a [VisibleSeries<'a>],
    w: f64,
    h: f64,
    cfg: &'a SceneConfig,
) -> Option<PreparedCartesian<'a>> {
    let is_spark = cfg.kind == ChartKind::Sparkline;
    let is_expanded = cfg.kind == ChartKind::StackedAreaExpanded;
    let is_stacked_area =
        matches!(cfg.kind, ChartKind::StackedArea | ChartKind::StackedAreaExpanded);
    let is_stacked_bar = cfg.kind == ChartKind::StackedBar;
    let is_diverging = cfg.kind == ChartKind::DivergingBar;
    let is_waterfall = cfg.kind == ChartKind::Waterfall;
    let is_stacked = is_stacked_area || is_stacked_bar || is_expanded;
    let is_bar = matches!(
        cfg.kind,
        ChartKind::Bar | ChartKind::StackedBar | ChartKind::DivergingBar | ChartKind::Waterfall
    );
    let is_log_y = matches!(cfg.y_scale, YScaleKind::Log { .. }) && !is_expanded;
    let is_log_y2 = matches!(cfg.y2_scale, YScaleKind::Log { .. }) && !is_expanded;
    let can_dual_axis = !is_spark
        && !is_expanded
        && !is_stacked_area
        && !is_stacked_bar
        && !is_diverging
        && !is_waterfall;
    let has_right_axis = can_dual_axis && visible.iter().any(|s| s.y_axis == YAxisSide::Right);
    let has_left_axis = !has_right_axis || visible.iter().any(|s| s.y_axis == YAxisSide::Left);

    let x_domain = cfg.x_domain.sanitize();
    let y_domain = cfg.y_domain.sanitize();
    let y2_domain = cfg.y2_domain.sanitize();

    let JoinedSeries {
        labels: joined_labels,
        matrix: joined_matrix,
        stride: joined_stride,
        aligned_x,
        mut warnings,
    } = prepare_series_join(visible, cfg);
    let raw_n = if joined_stride > 0 {
        joined_stride
    } else {
        visible.iter().map(|s| s.source.len()).max().unwrap_or(0)
    };
    if raw_n == 0 {
        return None;
    }

    let label_series_idx = visible.iter().position(|s| s.source.len() == raw_n).unwrap_or(0);
    let first_src = visible.get(label_series_idx).map(|s| &s.source);
    let raw_value_at = |si: usize, i: usize| -> f64 {
        if joined_stride > 0 {
            joined_matrix[si * joined_stride + i]
        } else {
            visible[si].source.value_at(i)
        }
    };
    let numeric_x = if let Some(ref xs) = aligned_x {
        Some(xs.as_slice())
    } else if joined_stride == 0 {
        first_src.and_then(|s| match s {
            SeriesSource::Numeric(nref) => nref.x(),
            _ => None,
        })
    } else {
        None
    };

    let cont_x = resolve_continuous_x(raw_n, cfg.x_scale, numeric_x, |i| {
        if joined_stride > 0 {
            std::borrow::Cow::Borrowed(joined_labels[i].as_str())
        } else {
            first_src.map_or_else(
                || std::borrow::Cow::Owned((i + 1).to_string()),
                |src| src.label_str(i),
            )
        }
    });
    let continuous_x_kind = cont_x.kind;
    if let Some(w_x) = cont_x.warning {
        warnings.push(w_x);
    }

    let waterfall_sorted_steps = if is_waterfall && !visible.is_empty() {
        let sorted_vals: Vec<f64> = match &cont_x.order {
            Some(ord) => ord.iter().map(|&raw_i| raw_value_at(0, raw_i)).collect(),
            None => (0..raw_n).map(|raw_i| raw_value_at(0, raw_i)).collect(),
        };
        compute_waterfall_steps(&sorted_vals, &cfg.waterfall_totals)
    } else {
        Vec::new()
    };

    let BrushedOrder { order, sorted_x, base_offset, n, source_spans } = apply_brush_and_lttb(
        BrushInput {
            visible,
            raw_n,
            order_opt: cont_x.order,
            sorted_x_opt: cont_x.sorted_x,
            w,
            cfg,
            is_stacked_area,
            is_expanded,
        },
        &raw_value_at,
    );
    if n == 0 {
        return None;
    }

    let value_at = |si: usize, pos: usize| -> f64 {
        let raw_i = match &order {
            Some(ord) => ord[pos],
            None => base_offset + pos,
        };
        raw_value_at(si, raw_i)
    };

    let waterfall_steps = if is_waterfall && !visible.is_empty() {
        (0..n)
            .map(|pos| {
                let sorted_pos = source_spans.get(pos).map_or(base_offset + pos, |&(lo, _)| lo);
                waterfall_sorted_steps[sorted_pos]
            })
            .collect()
    } else {
        Vec::new()
    };

    let (pos_totals, neg_totals, any_finite) = if is_stacked {
        let mut pt = vec![0.0_f64; n];
        let mut nt = if is_stacked_bar && !is_log_y { vec![0.0_f64; n] } else { Vec::new() };
        let mut af = vec![false; n];
        for si in 0..visible.len() {
            for pos in 0..n {
                let v = value_at(si, pos);
                if v.is_finite() {
                    af[pos] = true;
                    if is_stacked_bar && !is_log_y && v < 0.0 {
                        let next = nt[pos] + v;
                        nt[pos] = if next.is_finite() { next } else { -f64::MAX };
                    } else {
                        let next = pt[pos] + v.max(0.0);
                        pt[pos] = if next.is_finite() { next } else { f64::MAX };
                    }
                }
            }
        }
        (pt, nt, af)
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };

    let has_y_title = cfg.y_axis_title.is_some() || cfg.y2_axis_title.is_some();
    let pad_t = if is_spark {
        4.0
    } else if cfg.show_axes && has_y_title {
        32.0
    } else {
        20.0
    };
    let has_x_title = cfg.x_axis_title.as_deref().is_some_and(|t| !t.is_empty());
    let pad_b = if is_spark {
        4.0
    } else if cfg.show_axes {
        if has_x_title { 44.0 } else { 28.0 }
    } else {
        10.0
    };
    let plot_h = (h - pad_t - pad_b).max(30.0);

    let has_bar_series = visible.iter().any(|s| s.kind == Some(crate::data::SeriesKind::Bar));
    let pad_for_bars = is_bar || has_bar_series;

    let (y_scale, ticks, y2_pair) = compute_y_axes_and_ticks(
        &YAxisInputs {
            cfg,
            visible,
            n,
            pad_t,
            plot_h,
            is_bar: pad_for_bars,
            is_expanded,
            is_stacked_area,
            is_stacked_bar,
            is_waterfall,
            is_log_y,
            is_log_y2,
            has_left_axis,
            has_right_axis,
            y_domain,
            y2_domain,
            waterfall_steps: &waterfall_steps,
            pos_totals: &pos_totals,
            neg_totals: &neg_totals,
        },
        &value_at,
    );

    let y_min = match y_scale {
        Scale::Linear { domain_min, .. } | Scale::Log { domain_min, .. } => domain_min,
        _ => ticks.first().copied().unwrap_or(0.0),
    };

    let max_gutter = (w * 0.22).clamp(48.0, 88.0);
    let pad_l = if is_spark {
        4.0
    } else if cfg.show_axes && has_left_axis {
        estimate_axis_pad(
            &ticks,
            |t| {
                if is_expanded {
                    format!("{}%", t.round() as i64)
                } else {
                    format_opt(cfg.y_formatter.as_ref(), t)
                }
            },
            48.0,
            max_gutter,
        )
    } else {
        14.0
    };
    let pad_r = if is_spark {
        4.0
    } else if cfg.show_axes
        && let Some((_, ref r_ticks)) = y2_pair
    {
        estimate_axis_pad(r_ticks, |t| format_opt(cfg.y2_formatter.as_ref(), t), 52.0, max_gutter)
    } else {
        16.0
    };
    let plot_w = (w - pad_l - pad_r).max(40.0);

    let (x_scale, bar_slot_w) = build_x_scale_and_slot(
        continuous_x_kind,
        sorted_x.as_deref(),
        x_domain,
        n,
        pad_l,
        plot_w,
        pad_for_bars,
        pad_for_bars,
    );

    Some(PreparedCartesian {
        ctx: CartesianCtx {
            cfg,
            visible,
            n,
            pad_t,
            plot_h,
            bar_slot_w,
            is_spark,
            is_expanded,
            is_stacked_area,
            is_stacked_bar,
            is_diverging,
            is_waterfall,
            is_log_y,
            is_log_y2,
            has_left_axis,
            has_right_axis,
            y_scale,
            y_min,
            y2_scale: y2_pair.as_ref().map(|(s, _)| *s),
            x_scale,
            sorted_x,
            pos_totals,
            waterfall_steps,
            any_finite,
            order,
            base_offset,
            joined_labels,
            joined_matrix,
            joined_stride,
            label_series_idx,
        },
        pad_l,
        plot_w,
        ticks,
        y2_pair,
        source_spans,
        warnings,
    })
}
