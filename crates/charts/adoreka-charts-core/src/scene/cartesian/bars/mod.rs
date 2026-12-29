//! Bar mark renderers for Cartesian charts: Grouped Bar (Dual Y-Axis), `StackedBar`
//! (with diverging positive/negative stacking), `DivergingBar`, and `Waterfall`.

mod special;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::data::YAxisSide;
use crate::math::{rect_path, rounded_bar_path};

use super::super::{HitBucket, Paint, SceneOp, TextAlign, TextKind, TooltipRow, format_opt};
use super::prepare::CartesianCtx;

/// Prepends `+` to positive values unless the custom formatter already emitted a leading sign.
pub(super) fn format_signed_label(formatted: String, value: f64) -> String {
    if value > 0.0 && !formatted.starts_with('+') && !formatted.starts_with('-') {
        format!("+{formatted}")
    } else {
        formatted
    }
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(super) fn render_bars(
    ctx: &CartesianCtx<'_>,
    ops: &mut Vec<SceneOp>,
    hit_buckets: &mut [HitBucket],
) {
    let slot_w = ctx.bar_slot_w;
    let zero_y = if ctx.is_log_y { ctx.pad_t + ctx.plot_h } else { ctx.y_at(0.0) };
    let zero_y2 = if let Some(ref y2s) = ctx.y2_scale {
        if ctx.is_log_y2 { ctx.pad_t + ctx.plot_h } else { y2s.map(0.0) }
    } else {
        zero_y
    };

    if ctx.is_waterfall {
        special::render_waterfall(ctx, slot_w, ops, hit_buckets);
        return;
    }
    if ctx.is_diverging {
        special::render_diverging(ctx, slot_w, zero_y, ops, hit_buckets);
        return;
    }

    if ctx.is_stacked_bar {
        let show_stacked_labels = ctx.cfg.show_labels && ctx.n <= 24;
        let bar_w = (slot_w * 0.58).clamp(3.0, 40.0);
        for (i, bucket) in hit_buckets.iter_mut().enumerate().take(ctx.n) {
            let x = ctx.x_at(i) - bar_w * 0.5;
            let mut pos_acc = 0.0;
            let mut neg_acc = 0.0;
            let top_pos_si = (0..ctx.visible.len()).rev().find(|&si| {
                let v = ctx.value_at(si, i);
                v.is_finite() && v > 0.0
            });
            let bot_neg_si = if ctx.is_log_y {
                None
            } else {
                (0..ctx.visible.len()).rev().find(|&si| {
                    let v = ctx.value_at(si, i);
                    v.is_finite() && v < 0.0
                })
            };
            for (si, s) in ctx.visible.iter().enumerate() {
                let raw_v = ctx.value_at(si, i);
                if !raw_v.is_finite() {
                    bucket.rows.push(TooltipRow {
                        name: Arc::clone(&s.name),
                        color: Arc::clone(&s.color),
                        raw: f64::NAN,
                        value: Some("—".to_string()),
                        px: Some(ctx.x_at(i)),
                        py: None,
                        y_axis: s.y_axis,
                    });
                    continue;
                }
                let v = if ctx.is_log_y { raw_v.max(0.0) } else { raw_v };
                let (d, py_anchor) = if v >= 0.0 {
                    let next_pos = pos_acc + v;
                    let next_pos = if next_pos.is_finite() { next_pos } else { f64::MAX };
                    let y_top = ctx.y_at(next_pos);
                    let y_bot = if ctx.is_log_y && pos_acc <= 0.0 {
                        ctx.pad_t + ctx.plot_h
                    } else {
                        ctx.y_at(pos_acc)
                    };
                    pos_acc = next_pos;
                    let path_d = if Some(si) == top_pos_si {
                        rounded_bar_path(x, y_top, bar_w, y_bot - y_top, 5.0)
                    } else {
                        rect_path(x, y_top, bar_w, y_bot)
                    };
                    (path_d, y_top)
                } else {
                    let next_neg = neg_acc + v;
                    let next_neg = if next_neg.is_finite() { next_neg } else { -f64::MAX };
                    let y_top = ctx.y_at(neg_acc);
                    let y_bot = ctx.y_at(next_neg);
                    neg_acc = next_neg;
                    let path_d = if Some(si) == bot_neg_si {
                        rounded_bar_path(x, y_top, bar_w, y_top - y_bot, 5.0)
                    } else {
                        rect_path(x, y_top, bar_w, y_bot)
                    };
                    (path_d, y_bot)
                };
                if v != 0.0 && !d.is_empty() {
                    ops.push(SceneOp::Path {
                        d,
                        fill: Paint::Color(Arc::clone(&s.color)),
                        fill_opacity: 1.0,
                        stroke: Paint::None,
                        stroke_width: 0.0,
                    });
                }
                bucket.rows.push(TooltipRow {
                    name: Arc::clone(&s.name),
                    color: Arc::clone(&s.color),
                    raw: v,
                    value: None,
                    px: Some(ctx.x_at(i)),
                    py: Some(py_anchor),
                    y_axis: s.y_axis,
                });
            }
            if show_stacked_labels && pos_acc > 0.0 {
                ops.push(SceneOp::Text {
                    x: ctx.x_at(i),
                    y: (ctx.y_at(pos_acc) - 6.0).max(ctx.pad_t + 10.0),
                    text: format_opt(ctx.cfg.y_formatter.as_ref(), pos_acc),
                    align: TextAlign::Middle,
                    kind: TextKind::Value,
                });
            }
            if show_stacked_labels && neg_acc < 0.0 {
                ops.push(SceneOp::Text {
                    x: ctx.x_at(i),
                    y: (ctx.y_at(neg_acc) + 13.0).min(ctx.pad_t + ctx.plot_h - 4.0),
                    text: format_opt(ctx.cfg.y_formatter.as_ref(), neg_acc),
                    align: TextAlign::Middle,
                    kind: TextKind::Value,
                });
            }
        }
    } else {
        let max_group_w = if slot_w.is_finite() { slot_w.clamp(0.0, 54.0) } else { 0.0 };
        let group_w = (slot_w * 0.72).clamp(max_group_w.min(3.0), max_group_w);
        let sc = ctx.visible.len().max(1);
        let show_grouped_labels =
            ctx.cfg.show_labels && ctx.n <= 24 && ctx.n.saturating_mul(sc) <= 48;
        let raw_per = group_w / (sc as f64);
        let gap = if raw_per > 8.0 {
            3.0
        } else if raw_per > 4.0 {
            1.0
        } else {
            0.0
        };
        let bar_w = ((group_w - gap * (sc - 1) as f64) / (sc as f64)).max(1.0);
        let actual_group_w = bar_w * (sc as f64) + gap * (sc - 1) as f64;
        for (i, bucket) in hit_buckets.iter_mut().enumerate().take(ctx.n) {
            let start_x = ctx.x_at(i) - actual_group_w * 0.5;
            for (si, s) in ctx.visible.iter().enumerate() {
                let side = s.y_axis;
                let raw_v = ctx.value_at(si, i);
                let x = start_x + (si as f64) * (bar_w + gap);
                if !raw_v.is_finite() {
                    bucket.rows.push(TooltipRow {
                        name: Arc::clone(&s.name),
                        color: Arc::clone(&s.color),
                        raw: f64::NAN,
                        value: Some("—".to_string()),
                        px: Some(x + bar_w * 0.5),
                        py: None,
                        y_axis: side,
                    });
                    continue;
                }
                let v = raw_v;
                let y = ctx.y_at_side(side, v);
                let z_y = if side == YAxisSide::Right { zero_y2 } else { zero_y };
                let log_s = if side == YAxisSide::Right { ctx.is_log_y2 } else { ctx.is_log_y };
                let bar_y = if v >= 0.0 || log_s { y } else { z_y };
                let d = rounded_bar_path(x, bar_y, bar_w, z_y - y, 5.0);
                if !d.is_empty() {
                    ops.push(SceneOp::Path {
                        d,
                        fill: Paint::Color(Arc::clone(&s.color)),
                        fill_opacity: 1.0,
                        stroke: Paint::None,
                        stroke_width: 0.0,
                    });
                }
                if show_grouped_labels {
                    let ly = if v >= 0.0 || log_s {
                        (y - 6.0).max(ctx.pad_t + 10.0)
                    } else {
                        (y + 13.0).min(ctx.pad_t + ctx.plot_h - 4.0)
                    };
                    ops.push(SceneOp::Text {
                        x: x + bar_w * 0.5,
                        y: ly,
                        text: ctx.fmt_for_side(side, v),
                        align: TextAlign::Middle,
                        kind: TextKind::Value,
                    });
                }
                bucket.rows.push(TooltipRow {
                    name: Arc::clone(&s.name),
                    color: Arc::clone(&s.color),
                    raw: v,
                    value: None,
                    px: Some(x + bar_w * 0.5),
                    py: Some(y),
                    y_axis: side,
                });
            }
        }
    }
}
