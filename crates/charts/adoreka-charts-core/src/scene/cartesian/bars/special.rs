//! Specialized bar mark renderers: `Waterfall` and `DivergingBar`.

use std::sync::Arc;

use crate::math::{WaterfallStepKind, rounded_bar_path};

use super::super::super::{
    HitBucket, Paint, SceneOp, TextAlign, TextKind, TooltipRow, format_opt, palette_color,
};
use super::super::prepare::CartesianCtx;
use super::format_signed_label;

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(super) fn render_waterfall(
    ctx: &CartesianCtx<'_>,
    slot_w: f64,
    ops: &mut Vec<SceneOp>,
    hit_buckets: &mut [HitBucket],
) {
    let Some(s) = ctx.visible.first() else {
        return;
    };
    let bar_w = (slot_w * 0.56).clamp(3.0, 38.0);
    let total_col: Arc<str> = Arc::from(palette_color(&ctx.cfg.palette, 0));
    let up_col: Arc<str> = Arc::from(Paint::CandleUp.as_svg().as_ref());
    let down_col: Arc<str> = Arc::from(Paint::CandleDown.as_svg().as_ref());
    let lbl_total: Arc<str> = Arc::from("Total");
    let mut prev_right: Option<(f64, f64)> = None;

    for (i, bucket) in hit_buckets.iter_mut().enumerate().take(ctx.n) {
        let Some(&step) = ctx.waterfall_steps.get(i) else {
            continue;
        };
        let cx = ctx.x_at(i);
        let x = cx - bar_w * 0.5;
        if !step.end.is_finite() {
            prev_right = None;
            bucket.rows.push(TooltipRow {
                name: Arc::clone(&s.name),
                color: Arc::clone(&up_col),
                raw: f64::NAN,
                value: Some("—".to_string()),
                px: Some(cx),
                py: None,
                y_axis: s.y_axis,
            });
            continue;
        }

        let y_start = if ctx.is_log_y && step.start <= 0.0 {
            ctx.pad_t + ctx.plot_h
        } else {
            ctx.y_at(step.start)
        };
        let y_end = if ctx.is_log_y && step.end <= 0.0 {
            ctx.pad_t + ctx.plot_h
        } else {
            ctx.y_at(step.end)
        };

        if let Some((px_right, py_level)) = prev_right
            && x > px_right + 0.5
        {
            ops.push(SceneOp::Line {
                x1: px_right,
                y1: py_level,
                x2: x,
                y2: py_level,
                stroke: Paint::GridStrong,
                stroke_width: 1.0,
                dashed: true,
            });
        }

        let (paint, col_arc) = match step.kind {
            WaterfallStepKind::Increase => (Paint::CandleUp, Arc::clone(&up_col)),
            WaterfallStepKind::Decrease => (Paint::CandleDown, Arc::clone(&down_col)),
            WaterfallStepKind::Total => {
                (Paint::Color(Arc::clone(&total_col)), Arc::clone(&total_col))
            }
        };

        let top = y_start.min(y_end);
        let bh = (y_start - y_end).abs().max(2.0);
        let d = rounded_bar_path(x, top, bar_w, bh, 4.0);
        if !d.is_empty() {
            ops.push(SceneOp::Path {
                d,
                fill: paint,
                fill_opacity: 0.94,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
        }

        let val_txt = match step.kind {
            WaterfallStepKind::Total => format_opt(ctx.cfg.y_formatter.as_ref(), step.end),
            _ => format_signed_label(
                format_opt(ctx.cfg.y_formatter.as_ref(), step.delta),
                step.delta,
            ),
        };

        if ctx.cfg.show_labels && ctx.n <= 24 {
            let is_upward = match step.kind {
                WaterfallStepKind::Total => step.end >= 0.0,
                WaterfallStepKind::Increase => true,
                WaterfallStepKind::Decrease => false,
            };
            let ly = if is_upward {
                (top - 6.0).max(ctx.pad_t + 10.0)
            } else {
                (top + bh + 13.0).min(ctx.pad_t + ctx.plot_h - 4.0)
            };
            ops.push(SceneOp::Text {
                x: cx,
                y: ly,
                text: val_txt.clone(),
                align: TextAlign::Middle,
                kind: TextKind::Value,
            });
        }

        bucket.primary_value = match step.kind {
            WaterfallStepKind::Total => Some(f64::NAN),
            WaterfallStepKind::Increase | WaterfallStepKind::Decrease => Some(step.delta),
        };
        if step.kind == WaterfallStepKind::Total {
            bucket.rows.push(TooltipRow {
                name: Arc::clone(&lbl_total),
                color: col_arc,
                raw: step.end,
                value: Some(val_txt),
                px: Some(cx),
                py: Some(y_end),
                y_axis: s.y_axis,
            });
        } else {
            bucket.rows.push(TooltipRow {
                name: Arc::clone(&s.name),
                color: col_arc,
                raw: step.delta,
                value: Some(val_txt),
                px: Some(cx),
                py: Some(y_end),
                y_axis: s.y_axis,
            });
            bucket.rows.push(TooltipRow {
                name: Arc::clone(&lbl_total),
                color: Arc::clone(&total_col),
                raw: step.end,
                value: None,
                px: Some(cx),
                py: Some(y_end),
                y_axis: s.y_axis,
            });
        }
        prev_right = Some((x + bar_w, y_end));
    }
}

pub(super) fn render_diverging(
    ctx: &CartesianCtx<'_>,
    slot_w: f64,
    zero_y: f64,
    ops: &mut Vec<SceneOp>,
    hit_buckets: &mut [HitBucket],
) {
    let Some(s) = ctx.visible.first() else {
        return;
    };
    let bar_w = (slot_w * 0.56).clamp(3.0, 38.0);
    let pos_col: Arc<str> = Arc::from(palette_color(&ctx.cfg.palette, 0));
    let neg_col: Arc<str> = Arc::from(palette_color(&ctx.cfg.palette, 3));
    for (i, bucket) in hit_buckets.iter_mut().enumerate().take(ctx.n) {
        let raw_v = ctx.value_at(0, i);
        if !raw_v.is_finite() {
            bucket.rows.push(TooltipRow {
                name: Arc::clone(&s.name),
                color: Arc::clone(&pos_col),
                raw: f64::NAN,
                value: Some("—".to_string()),
                px: Some(ctx.x_at(i)),
                py: None,
                y_axis: s.y_axis,
            });
            continue;
        }
        let v = raw_v;
        let x = ctx.x_at(i) - bar_w * 0.5;
        let y_val = ctx.y_at(v);
        let bh = zero_y - y_val;
        let col_arc = if v >= 0.0 { Arc::clone(&pos_col) } else { Arc::clone(&neg_col) };
        let d = rounded_bar_path(x, if v >= 0.0 { y_val } else { zero_y }, bar_w, bh, 5.0);
        if !d.is_empty() {
            ops.push(SceneOp::Path {
                d,
                fill: Paint::Color(Arc::clone(&col_arc)),
                fill_opacity: 1.0,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
        }
        let txt = format_signed_label(format_opt(ctx.cfg.y_formatter.as_ref(), v), v);
        if ctx.cfg.show_labels && ctx.n <= 24 {
            ops.push(SceneOp::Text {
                x: ctx.x_at(i),
                y: if v >= 0.0 {
                    (y_val - 6.0).max(ctx.pad_t + 10.0)
                } else {
                    (y_val + 13.0).min(ctx.pad_t + ctx.plot_h - 4.0)
                },
                text: txt.clone(),
                align: TextAlign::Middle,
                kind: TextKind::Value,
            });
        }
        bucket.rows.push(TooltipRow {
            name: Arc::clone(&s.name),
            color: col_arc,
            raw: v,
            value: Some(txt),
            px: Some(ctx.x_at(i)),
            py: Some(y_val),
            y_axis: s.y_axis,
        });
    }
}
