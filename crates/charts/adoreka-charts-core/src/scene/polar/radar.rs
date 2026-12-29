//! Radar chart scene builder.

use std::sync::Arc;

use crate::data::YAxisSide;
use crate::math::push_f64_2;

use super::super::{
    HitBucket, HitMode, Paint, PlotBox, SceneConfig, SceneIr, SceneOp, SceneStats, TextAlign,
    TextKind, TooltipRow, VisibleSeries, empty_scene, format_opt,
};
use super::{polar_ratio, resolve_polar_domain, sanitize_non_neg};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_radar_scene(
    visible: &[VisibleSeries<'_>],
    w: f64,
    h: f64,
    cfg: &SceneConfig,
) -> SceneIr {
    let Some(axis_series) = visible.iter().find(|s| !s.source.is_empty()) else {
        return empty_scene(w, h, HitMode::PolarRadar);
    };
    let n = axis_series.source.len();
    if visible.is_empty() || n < 3 {
        return empty_scene(w, h, HitMode::PolarRadar);
    }

    let cx = w * 0.5;
    let cy = h * 0.5;
    let r = (w.min(h) * 0.5 - 34.0).max(24.0);
    let max_pos = visible
        .iter()
        .flat_map(|s| (0..s.source.len()).map(|i| sanitize_non_neg(s.source.value_at(i))))
        .fold(0.0_f64, f64::max);
    let (d_min, d_max) = resolve_polar_domain(cfg.y_domain, max_pos);

    let angles: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = (i as f64 / n as f64) * std::f64::consts::TAU - std::f64::consts::FRAC_PI_2;
            a.sin_cos()
        })
        .collect();

    let mut ops = Vec::with_capacity(4 + n * 2 + visible.len());
    let mut hit_buckets = Vec::with_capacity(n);

    if cfg.show_grid {
        for level in 1..=4 {
            let lr = r * (f64::from(level) / 4.0);
            let mut poly = String::with_capacity(n * 18 + 2);
            for (i, &(sa, ca)) in angles.iter().enumerate() {
                poly.push_str(if i == 0 { "M" } else { " L" });
                push_f64_2(&mut poly, cx + lr * ca);
                poly.push(' ');
                push_f64_2(&mut poly, cy + lr * sa);
            }
            poly.push_str(" Z");
            ops.push(SceneOp::Path {
                d: poly,
                fill: Paint::None,
                fill_opacity: 1.0,
                stroke: Paint::Grid,
                stroke_width: 1.0,
            });
        }
    }

    for (i, &(sa, ca)) in angles.iter().enumerate() {
        let label = axis_series.source.label_str(i).into_owned();
        let ex = cx + r * ca;
        let ey = cy + r * sa;
        if cfg.show_grid {
            ops.push(SceneOp::Line {
                x1: cx,
                y1: cy,
                x2: ex,
                y2: ey,
                stroke: Paint::Grid,
                stroke_width: 1.0,
                dashed: false,
            });
        }
        if cfg.show_axes {
            ops.push(SceneOp::Text {
                x: cx + (r + 16.0) * ca,
                y: cy + (r + 16.0) * sa + 4.0,
                text: label.clone(),
                align: TextAlign::Middle,
                kind: TextKind::Axis,
            });
        }
        let mut rows = Vec::with_capacity(visible.len());
        for s in visible {
            let val = sanitize_non_neg(s.source.value_at(i));
            rows.push(TooltipRow {
                name: Arc::clone(&s.name),
                color: Arc::clone(&s.color),
                raw: val,
                value: None,
                px: None,
                py: None,
                y_axis: YAxisSide::Left,
            });
        }
        hit_buckets.push(HitBucket {
            index: i,
            label,
            x: Some(ex),
            y: Some(ey),
            in_r: None,
            out_r: None,
            start_deg: None,
            end_deg: None,
            primary_value: None,
            rows,
        });
    }

    let show_radar_labels = cfg.show_labels && cfg.show_axes && n <= 12 && visible.len() <= 3;
    for s in visible {
        let mut poly = String::with_capacity(n * 18 + 2);
        for (i, &(sa, ca)) in angles.iter().enumerate() {
            let raw_v = s.source.value_at(i);
            let val = sanitize_non_neg(raw_v);
            let pr = polar_ratio(val, d_min, d_max) * r;
            poly.push_str(if i == 0 { "M" } else { " L" });
            push_f64_2(&mut poly, cx + pr * ca);
            poly.push(' ');
            push_f64_2(&mut poly, cy + pr * sa);
            if show_radar_labels && raw_v.is_finite() {
                let lr = (pr + 8.0).min(r + 4.0);
                ops.push(SceneOp::Text {
                    x: cx + lr * ca,
                    y: cy + lr * sa + 3.0,
                    text: format_opt(cfg.y_formatter.as_ref(), val),
                    align: TextAlign::Middle,
                    kind: TextKind::Value,
                });
            }
        }
        poly.push_str(" Z");
        if !poly.is_empty() {
            ops.push(SceneOp::Path {
                d: poly,
                fill: Paint::Color(Arc::clone(&s.color)),
                fill_opacity: 0.22,
                stroke: Paint::Color(Arc::clone(&s.color)),
                stroke_width: 2.0,
            });
        }
    }

    SceneIr {
        width: w,
        height: h,
        plot_box: PlotBox { x: 0.0, y: 0.0, w, h },
        ops,
        gradients: Vec::new(),
        hit_buckets,
        hit_mode: HitMode::PolarRadar,
        stats: SceneStats::default(),
        formatter: cfg.y_formatter.clone(),
        y2_formatter: None,
        x_scale: None,
        y_scale: None,
        y2_scale: None,
        clip_marks: false,
        warnings: Vec::new(),
    }
}
