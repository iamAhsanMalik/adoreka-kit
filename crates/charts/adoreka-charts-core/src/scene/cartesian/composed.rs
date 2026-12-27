//! Composed Cartesian mark renderer mixing per-series `Bar`, `Area`, `Line`, and `Scatter`
//! geometries inside a single shared coordinate frame and optional dual Y-axis.

use std::sync::Arc;

use crate::data::{ChartKind, SeriesKind, YAxisSide};
use crate::math::{build_area_band_path, build_curve_path, rect_path, rounded_bar_path};

use super::super::{
    HitBucket, LinearGradientDef, Paint, SceneOp, TextAlign, TextKind, TooltipRow, format_opt,
};
use super::prepare::CartesianCtx;

fn effective_series_kind(override_kind: Option<SeriesKind>, chart_kind: ChartKind) -> SeriesKind {
    if let Some(k) = override_kind {
        return k;
    }
    match chart_kind {
        ChartKind::Bar | ChartKind::StackedBar | ChartKind::DivergingBar | ChartKind::Waterfall => {
            SeriesKind::Bar
        }
        ChartKind::Area | ChartKind::StackedArea | ChartKind::StackedAreaExpanded => {
            SeriesKind::Area
        }
        ChartKind::Scatter => SeriesKind::Scatter,
        _ => SeriesKind::Line,
    }
}

fn bar_baseline(ctx: &CartesianCtx<'_>, side: YAxisSide) -> f64 {
    let is_log = if side == YAxisSide::Right { ctx.is_log_y2 } else { ctx.is_log_y };
    if is_log {
        ctx.pad_t + ctx.plot_h
    } else {
        ctx.y_at_side(side, 0.0).clamp(ctx.pad_t, ctx.pad_t + ctx.plot_h)
    }
}

fn emit_bar_series(
    ctx: &CartesianCtx<'_>,
    si: usize,
    bar_idx: usize,
    bar_count: usize,
    ops: &mut Vec<SceneOp>,
    rows_matrix: &mut [Vec<Option<TooltipRow>>],
) {
    let s = &ctx.visible[si];
    let side = s.y_axis;
    let group_w = (ctx.bar_slot_w * 0.72).max(6.0);
    let gap = if bar_count > 1 { 3.0 } else { 0.0 };
    let bar_w = ((group_w - gap * (bar_count.saturating_sub(1) as f64)) / bar_count as f64)
        .clamp(2.0, 42.0);
    let total_w = bar_w * (bar_count as f64) + gap * (bar_count.saturating_sub(1) as f64);
    let base_y = bar_baseline(ctx, side);

    for (pos, row_slots) in rows_matrix.iter_mut().enumerate().take(ctx.n) {
        let raw = ctx.value_at(si, pos);
        let cx = ctx.x_at(pos);
        let bx = cx - total_w * 0.5 + (bar_idx as f64) * (bar_w + gap);
        if !raw.is_finite() {
            row_slots[si] = Some(TooltipRow {
                name: Arc::clone(&s.name),
                color: Arc::clone(&s.color),
                raw: f64::NAN,
                value: Some("—".into()),
                px: Some(bx + bar_w * 0.5),
                py: None,
                y_axis: side,
            });
            continue;
        }
        let py = ctx.y_at_side(side, raw);
        let d = if py <= base_y {
            rounded_bar_path(bx, py, bar_w, (base_y - py).max(0.0), 3.0)
        } else {
            rect_path(bx, base_y, bar_w, py)
        };
        if !d.is_empty() {
            ops.push(SceneOp::Path {
                d,
                fill: Paint::Color(Arc::clone(&s.color)),
                fill_opacity: 0.9,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
            if ctx.cfg.show_labels && ctx.n <= 24 {
                let fmt = if side == YAxisSide::Right {
                    ctx.cfg.y2_formatter.as_ref()
                } else {
                    ctx.cfg.y_formatter.as_ref()
                };
                let label_y = if py <= base_y {
                    (py - 5.0).max(ctx.pad_t + 9.0)
                } else {
                    (py + 12.0).min(ctx.pad_t + ctx.plot_h + 12.0)
                };
                ops.push(SceneOp::Text {
                    x: bx + bar_w * 0.5,
                    y: label_y,
                    text: format_opt(fmt, raw),
                    align: TextAlign::Middle,
                    kind: TextKind::Value,
                });
            }
        }
        row_slots[si] = Some(TooltipRow {
            name: Arc::clone(&s.name),
            color: Arc::clone(&s.color),
            raw,
            value: None,
            px: Some(bx + bar_w * 0.5),
            py: Some(py),
            y_axis: side,
        });
    }
}

fn emit_curve_or_scatter_series(
    ctx: &CartesianCtx<'_>,
    si: usize,
    kind: SeriesKind,
    ops: &mut Vec<SceneOp>,
    gradients: &mut Vec<LinearGradientDef>,
    rows_matrix: &mut [Vec<Option<TooltipRow>>],
) {
    let s = &ctx.visible[si];
    let side = s.y_axis;
    let is_area = kind == SeriesKind::Area;
    let y_base = if side == YAxisSide::Right && ctx.has_right_axis {
        ctx.pad_t + ctx.plot_h
    } else {
        ctx.y_at(ctx.y_min)
    };
    let mut top_pts = Vec::with_capacity(ctx.n);
    let mut bot_pts = if is_area { Vec::with_capacity(ctx.n) } else { Vec::new() };

    for (pos, row_slots) in rows_matrix.iter_mut().enumerate().take(ctx.n) {
        let raw = ctx.value_at(si, pos);
        let px = ctx.x_at(pos);
        if !raw.is_finite() {
            top_pts.push((px, f64::NAN));
            if is_area {
                bot_pts.push((px, f64::NAN));
            }
            row_slots[si] = Some(TooltipRow {
                name: Arc::clone(&s.name),
                color: Arc::clone(&s.color),
                raw: f64::NAN,
                value: Some("—".into()),
                px: Some(px),
                py: None,
                y_axis: side,
            });
            continue;
        }
        let py = ctx.y_at_side(side, raw);
        top_pts.push((px, py));
        if is_area {
            bot_pts.push((px, y_base));
        }
        row_slots[si] = Some(TooltipRow {
            name: Arc::clone(&s.name),
            color: Arc::clone(&s.color),
            raw,
            value: None,
            px: Some(px),
            py: Some(py),
            y_axis: side,
        });
    }

    if is_area {
        let band_d = build_area_band_path(&top_pts, &bot_pts, ctx.cfg.curve);
        if !band_d.is_empty() {
            let gid = format!("dx-grad-composed-{si}");
            gradients.push(LinearGradientDef {
                id: gid.clone(),
                color: s.color.to_string(),
                top_opacity: 0.34,
                bot_opacity: 0.02,
            });
            ops.push(SceneOp::Path {
                d: band_d,
                fill: Paint::Gradient(Arc::from(gid)),
                fill_opacity: 1.0,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
        }
    }
    if kind != SeriesKind::Scatter {
        let curve_d = build_curve_path(&top_pts, ctx.cfg.curve);
        if !curve_d.is_empty() {
            ops.push(SceneOp::Path {
                d: curve_d,
                fill: Paint::None,
                fill_opacity: 1.0,
                stroke: Paint::Color(Arc::clone(&s.color)),
                stroke_width: 2.3,
            });
        }
    }
    if kind == SeriesKind::Scatter || ctx.cfg.show_dots {
        for &(px, py) in &top_pts {
            if !px.is_finite() || !py.is_finite() {
                continue;
            }
            ops.push(SceneOp::Circle {
                cx: px,
                cy: py,
                r: if kind == SeriesKind::Scatter { 4.8 } else { 3.6 },
                fill: Paint::Color(Arc::clone(&s.color)),
                fill_opacity: if kind == SeriesKind::Scatter { 0.9 } else { 1.0 },
                stroke: Paint::Surface,
                stroke_width: 1.8,
            });
        }
    }
}

/// Renders mixed-geometry series (`Bar` behind `Area` / `Line` / `Scatter`) while preserving
/// original series ordering in every [`HitBucket`].
pub(super) fn render_composed(
    ctx: &CartesianCtx<'_>,
    ops: &mut Vec<SceneOp>,
    gradients: &mut Vec<LinearGradientDef>,
    hit_buckets: &mut [HitBucket],
) {
    let series_count = ctx.visible.len();
    let kinds: Vec<SeriesKind> =
        ctx.visible.iter().map(|s| effective_series_kind(s.kind, ctx.cfg.kind)).collect();
    let bar_count = kinds.iter().filter(|&&k| k == SeriesKind::Bar).count();
    let mut rows_matrix: Vec<Vec<Option<TooltipRow>>> =
        (0..ctx.n).map(|_| vec![None; series_count]).collect();

    let mut bar_idx = 0;
    for (si, &k) in kinds.iter().enumerate() {
        if k == SeriesKind::Bar {
            emit_bar_series(ctx, si, bar_idx, bar_count, ops, &mut rows_matrix);
            bar_idx += 1;
        }
    }
    for (si, &k) in kinds.iter().enumerate() {
        if k != SeriesKind::Bar {
            emit_curve_or_scatter_series(ctx, si, k, ops, gradients, &mut rows_matrix);
        }
    }

    for (pos, row_slots) in rows_matrix.into_iter().enumerate() {
        if let Some(bucket) = hit_buckets.get_mut(pos) {
            bucket.rows.extend(row_slots.into_iter().flatten());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::data::{ChartKind, ChartSeries, DataPoint, SeriesKind, YAxisSide};
    use crate::scene::{SceneConfig, SceneOp, build_chart_scene};

    #[test]
    fn composed_bar_line_scatter_dual_axis_preserves_series_order() {
        let series = vec![
            ChartSeries::new(
                "Revenue",
                vec![
                    DataPoint::new("Q1", 100.0),
                    DataPoint::new("Q2", 140.0),
                    DataPoint::new("Q3", 120.0),
                ],
            )
            .with_kind(SeriesKind::Bar),
            ChartSeries::new(
                "Margin %",
                vec![
                    DataPoint::new("Q1", 18.0),
                    DataPoint::new("Q2", 24.0),
                    DataPoint::new("Q3", 21.0),
                ],
            )
            .with_kind(SeriesKind::Line)
            .with_y_axis(YAxisSide::Right),
            ChartSeries::new(
                "Alerts",
                vec![
                    DataPoint::new("Q1", 90.0),
                    DataPoint::new("Q2", f64::NAN),
                    DataPoint::new("Q3", 115.0),
                ],
            )
            .with_kind(SeriesKind::Scatter),
        ];
        let cfg = SceneConfig::new(ChartKind::Line).with_size(640.0, 280.0);
        let scene = build_chart_scene(&series, &[], &BTreeSet::new(), &cfg);

        assert!(scene.y2_scale.is_some());
        assert_eq!(scene.hit_buckets.len(), 3);
        let names: Vec<&str> = scene.hit_buckets[0].rows.iter().map(|r| r.name.as_ref()).collect();
        assert_eq!(names, vec!["Revenue", "Margin %", "Alerts"]);

        let has_circle = scene.ops.iter().any(|op| matches!(op, SceneOp::Circle { .. }));
        assert!(has_circle);
        let svg = scene.to_svg_string();
        assert!(!svg.contains("NaN"));
        assert!(!svg.contains("inf"));
    }
}
