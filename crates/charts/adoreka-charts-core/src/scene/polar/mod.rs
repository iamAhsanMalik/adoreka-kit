//! Polar chart scene builders: Pie, Donut, Radar, and `RadialBar` (with custom `y_formatter`).

mod radar;
mod radial;

use std::sync::Arc;

use crate::data::{ChartKind, YAxisSide};
use crate::math::donut_arc_path;

use super::{
    HitBucket, HitMode, Paint, PlotBox, ScaleDomain, SceneConfig, SceneIr, SceneOp, SceneStats,
    TextAlign, TextKind, TooltipRow, VisibleSeries, empty_scene, format_opt, palette_color,
};

pub(crate) use radar::build_radar_scene;
pub(crate) use radial::build_radial_bar_scene;

#[inline]
pub(super) fn sanitize_non_neg(v: f64) -> f64 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

/// Resolves a sanitized non-negative `(lo, hi)` domain for polar charts (`Radar`/`RadialBar`),
/// honoring configured `y_domain` bounds while preventing zero/inverted spans.
#[inline]
pub(super) fn resolve_polar_domain(y_domain: ScaleDomain, max_pos: f64) -> (f64, f64) {
    let d = y_domain.sanitize();
    let lo = d.min.map_or(0.0, sanitize_non_neg);
    let hi_raw = d.max.map_or_else(
        || if max_pos > lo { max_pos } else { lo + if lo > 0.0 { lo * 0.2 } else { 1.0 } },
        sanitize_non_neg,
    );
    let hi = if hi_raw > lo {
        hi_raw
    } else {
        let pad = if lo > 0.0 { lo * 0.2 } else { 1.0 };
        let cand = lo + pad;
        if cand.is_finite() && cand > lo { cand } else { f64::MAX }
    };
    (lo, hi)
}

/// Overflow-safe normalized ratio `(val - lo) / (hi - lo)` clamped to `[0.0, 1.0]`.
#[inline]
pub(super) fn polar_ratio(val: f64, lo: f64, hi: f64) -> f64 {
    let span = hi - lo;
    if span.is_finite() && span > 0.0 {
        ((val - lo) / span).clamp(0.0, 1.0)
    } else {
        let half_span = hi * 0.5 - lo * 0.5;
        if half_span.is_finite() && half_span > 0.0 {
            ((val * 0.5 - lo * 0.5) / half_span).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_pie_donut_scene(
    visible: &[VisibleSeries<'_>],
    w: f64,
    h: f64,
    cfg: &SceneConfig,
) -> SceneIr {
    let Some(s) = visible.first() else {
        return empty_scene(w, h, HitMode::PolarSlice);
    };
    let n = s.source.len();
    if n == 0 {
        return empty_scene(w, h, HitMode::PolarSlice);
    }

    let mut ops = Vec::with_capacity(n + 2);
    let mut hit_buckets = Vec::with_capacity(n);
    let cx = w * 0.5;
    let cy = h * 0.5;
    let out_r = (w.min(h) * 0.5 - 24.0).max(24.0);
    let inner_ratio =
        if cfg.inner_radius.is_finite() { cfg.inner_radius.clamp(0.25, 0.85) } else { 0.62 };
    let in_r = if cfg.kind == ChartKind::Donut { out_r * inner_ratio } else { 0.0 };

    let max_v = (0..n).map(|i| sanitize_non_neg(s.source.value_at(i))).fold(0.0_f64, f64::max);
    let norm_total = if max_v > 0.0 {
        (0..n).map(|i| sanitize_non_neg(s.source.value_at(i)) / max_v).sum::<f64>()
    } else {
        0.0
    };
    let mut angle = -90.0_f64;
    let show_slice_labels = cfg.show_labels && n <= 12;
    let label_r =
        if cfg.kind == ChartKind::Donut { f64::midpoint(in_r, out_r) } else { out_r * 0.65 };

    for i in 0..n {
        let v = sanitize_non_neg(s.source.value_at(i));
        let pct = if norm_total > 0.0 { ((v / max_v) / norm_total) * 100.0 } else { 0.0 };
        let sweep = if norm_total > 0.0 { ((v / max_v) / norm_total) * 360.0 } else { 0.0 };
        let color =
            s.source.point_color(i).map_or_else(|| palette_color(&cfg.palette, i), str::to_string);
        let col_arc: Arc<str> = Arc::from(color.as_str());
        let label = s.source.label_str(i).into_owned();

        if sweep > 0.0 {
            let d = donut_arc_path(cx, cy, in_r, out_r, angle + 90.0, angle + sweep + 90.0);
            if !d.is_empty() {
                ops.push(SceneOp::Path {
                    d,
                    fill: Paint::Color(Arc::clone(&col_arc)),
                    fill_opacity: 1.0,
                    stroke: Paint::Surface,
                    stroke_width: 2.0,
                });
            }
            if show_slice_labels && sweep >= 12.0 {
                let mid_rad = (angle + sweep * 0.5).to_radians();
                ops.push(SceneOp::Text {
                    x: cx + mid_rad.cos() * label_r,
                    y: cy + mid_rad.sin() * label_r + 4.0,
                    text: format!("{pct:.0}%"),
                    align: TextAlign::Middle,
                    kind: TextKind::Value,
                });
            }
        }
        hit_buckets.push(HitBucket {
            index: i,
            label,
            x: None,
            y: None,
            in_r: Some(in_r),
            out_r: Some(out_r),
            start_deg: Some(angle),
            end_deg: Some(angle + sweep),
            primary_value: Some(v),
            rows: vec![TooltipRow {
                name: Arc::clone(&s.name),
                color: col_arc,
                raw: v,
                value: Some(format!("{} ({pct:.1}%)", format_opt(cfg.y_formatter.as_ref(), v))),
                px: None,
                py: None,
                y_axis: YAxisSide::Left,
            }],
        });
        angle += sweep;
    }

    if cfg.kind == ChartKind::Donut && !cfg.center_label.is_empty() {
        ops.push(SceneOp::Text {
            x: cx,
            y: cy + 5.0,
            text: cfg.center_label.clone(),
            align: TextAlign::Middle,
            kind: TextKind::Kpi,
        });
        if !cfg.center_sublabel.is_empty() {
            ops.push(SceneOp::Text {
                x: cx,
                y: cy + 22.0,
                text: cfg.center_sublabel.clone(),
                align: TextAlign::Middle,
                kind: TextKind::Axis,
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
        hit_mode: HitMode::PolarSlice,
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
