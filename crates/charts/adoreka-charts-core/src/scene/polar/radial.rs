//! `RadialBar` chart scene builder.

use std::sync::Arc;

use crate::data::YAxisSide;
use crate::math::donut_arc_path;

use super::super::{
    HitBucket, HitMode, Paint, PlotBox, SceneConfig, SceneIr, SceneOp, SceneStats, TextAlign,
    TextKind, TooltipRow, VisibleSeries, empty_scene, format_opt, palette_color,
};
use super::{polar_ratio, resolve_polar_domain, sanitize_non_neg};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_radial_bar_scene(
    visible: &[VisibleSeries<'_>],
    w: f64,
    h: f64,
    cfg: &SceneConfig,
) -> SceneIr {
    let Some(s) = visible.iter().find(|s| !s.source.is_empty()) else {
        return empty_scene(w, h, HitMode::PolarRing);
    };
    let n = s.source.len();
    let cx = w * 0.5;
    let cy = if cfg.radial_semi { h * 0.78 } else { h * 0.5 };
    let outer_max = if cfg.radial_semi {
        (w * 0.44).min(h * 0.68).max(20.0)
    } else {
        (w.min(h) * 0.42).max(24.0)
    };
    let max_pos = (0..n).map(|i| sanitize_non_neg(s.source.value_at(i))).fold(0.0_f64, f64::max);
    let (d_min, d_max) = resolve_polar_domain(cfg.y_domain, max_pos);
    let show_ring_labels = cfg.show_labels && n <= 12;

    let ring_band = (outer_max * 0.68) / (n as f64);
    let gap = (ring_band * 0.22).min(6.0);
    let start_base = if cfg.radial_semi { 270.0 } else { 0.0 };
    let full_sweep = if cfg.radial_semi { 180.0 } else { 359.5 };

    let mut ops = Vec::with_capacity(n * 2 + 2);
    let mut hit_buckets = Vec::with_capacity(n);

    for i in 0..n {
        let out_r = (outer_max - (i as f64) * ring_band).max(2.0);
        let thickness = (ring_band - gap).max(1.0);
        let in_r = (out_r - thickness).max(0.0).min((out_r - 1.0).max(0.0));
        let col =
            s.source.point_color(i).map_or_else(|| palette_color(&cfg.palette, i), str::to_string);
        let col_arc: Arc<str> = Arc::from(col.as_str());
        let label = s.source.label_str(i).into_owned();

        let track_d = donut_arc_path(cx, cy, in_r, out_r, start_base, start_base + full_sweep);
        if !track_d.is_empty() {
            ops.push(SceneOp::Path {
                d: track_d,
                fill: Paint::Grid,
                fill_opacity: 0.12,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
        }

        let raw_v = s.source.value_at(i);
        let v = sanitize_non_neg(raw_v);
        let ratio = polar_ratio(v, d_min, d_max);
        let sweep = if v > d_min && ratio > 0.0 {
            (ratio * full_sweep).clamp(0.5, full_sweep)
        } else {
            0.0
        };
        if sweep > 0.0 {
            let val_d = donut_arc_path(cx, cy, in_r, out_r, start_base, start_base + sweep);
            if !val_d.is_empty() {
                ops.push(SceneOp::Path {
                    d: val_d,
                    fill: Paint::Color(Arc::clone(&col_arc)),
                    fill_opacity: 0.92,
                    stroke: Paint::None,
                    stroke_width: 0.0,
                });
            }
        }

        let mid_r = f64::midpoint(in_r, out_r);
        let (ms, mc) = (start_base + sweep - 90.0).to_radians().sin_cos();
        let px = cx + mid_r * mc;
        let py = cy + mid_r * ms;
        if show_ring_labels && raw_v.is_finite() {
            ops.push(SceneOp::Text {
                x: px,
                y: py + 4.0,
                text: format_opt(cfg.y_formatter.as_ref(), v),
                align: TextAlign::Middle,
                kind: TextKind::Value,
            });
        }
        hit_buckets.push(HitBucket {
            index: i,
            label,
            x: Some(px),
            y: Some(py),
            in_r: Some(in_r),
            out_r: Some(out_r),
            start_deg: Some(start_base),
            end_deg: Some(start_base + sweep),
            primary_value: Some(v),
            rows: vec![TooltipRow {
                name: Arc::clone(&s.name),
                value: None,
                raw: v,
                color: col_arc,
                px: Some(px),
                py: Some(py),
                y_axis: YAxisSide::Left,
            }],
        });
    }

    if !cfg.center_label.is_empty() {
        ops.push(SceneOp::Text {
            x: cx,
            y: cy - 4.0,
            text: cfg.center_label.clone(),
            align: TextAlign::Middle,
            kind: TextKind::Kpi,
        });
    }
    if !cfg.center_sublabel.is_empty() {
        ops.push(SceneOp::Text {
            x: cx,
            y: cy + 14.0,
            text: cfg.center_sublabel.clone(),
            align: TextAlign::Middle,
            kind: TextKind::Axis,
        });
    }

    SceneIr {
        width: w,
        height: h,
        plot_box: PlotBox {
            x: cx - outer_max,
            y: cy - outer_max,
            w: outer_max * 2.0,
            h: outer_max * 2.0,
        },
        ops,
        gradients: Vec::new(),
        hit_buckets,
        hit_mode: HitMode::PolarRing,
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
