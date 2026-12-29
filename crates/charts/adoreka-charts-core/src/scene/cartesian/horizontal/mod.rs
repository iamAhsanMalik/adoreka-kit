//! Horizontal bar scene builder with negative-bar zero anchoring, `YScaleKind::Log` support,
//! dynamic right-label padding, `brush_range` slicing, and vertical reference overlays.

mod marks;

use crate::math::{nice_ticks, rect_path};

use super::super::layout::compute_brush_window;
use super::super::overlays::{emit_axis_titles, estimate_axis_pad};
use super::super::{
    HitMode, Paint, PlotBox, Scale, SceneConfig, SceneIr, SceneOp, SceneStats, TextAlign, TextKind,
    VisibleSeries, YScaleKind, empty_scene, format_opt,
};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_horizontal_bar_scene(
    visible: &[VisibleSeries<'_>],
    w: f64,
    h: f64,
    cfg: &SceneConfig,
) -> SceneIr {
    let Some(s) = visible.first() else {
        return empty_scene(w, h, HitMode::CartesianY);
    };
    let raw_n = s.source.len();
    if raw_n == 0 {
        return empty_scene(w, h, HitMode::CartesianY);
    }

    let (base_offset, brushed_n, remapped) = compute_brush_window(raw_n, cfg.brush_range);
    let kept_indices: Option<Vec<usize>> =
        if cfg.downsample_mode == crate::data::DownsampleMode::Lttb {
            let cap = cfg.max_points.unwrap_or_else(|| {
                ((w - 64.0).max(40.0) * 2.0).round().clamp(256.0, 2048.0) as usize
            });
            if cap >= 3 && brushed_n > cap {
                Some(crate::math::lttb_downsample_by(
                    brushed_n,
                    |k| s.source.value_at(base_offset + k),
                    cap,
                ))
            } else {
                None
            }
        } else {
            None
        };
    let n = kept_indices.as_ref().map_or(brushed_n, Vec::len);
    let source_spans: Vec<(usize, usize)> = if let Some(ref kept) = kept_indices {
        kept.iter().map(|&k| (base_offset + k, base_offset + k)).collect()
    } else if remapped {
        (0..brushed_n).map(|k| (base_offset + k, base_offset + k)).collect()
    } else {
        Vec::new()
    };
    let raw_idx_of = |k: usize| -> usize {
        match &kept_indices {
            Some(kept) => base_offset + kept[k],
            None => base_offset + k,
        }
    };

    let is_log = matches!(cfg.y_scale, YScaleKind::Log { .. });
    let mut max_label_chars = 8usize;
    let mut data_min = 0.0_f64;
    let mut pos_min = f64::INFINITY;
    let mut data_max = 0.0_f64;
    let mut any_nonzero = false;
    let mut sample_vals: Vec<f64> = Vec::with_capacity(n.min(4));
    for k in 0..n {
        let i = raw_idx_of(k);
        let lbl_len = s.source.label_str(i).chars().count();
        if lbl_len > max_label_chars {
            max_label_chars = lbl_len;
        }
        let v = s.source.value_at(i);
        if v.is_finite() {
            data_min = data_min.min(v);
            if v > 0.0 {
                pos_min = pos_min.min(v);
            }
            data_max = data_max.max(v);
            if v != 0.0 {
                any_nonzero = true;
            }
            if sample_vals.len() < 4 || v.abs() > sample_vals[0].abs() {
                if sample_vals.len() < 4 {
                    sample_vals.push(v);
                } else {
                    sample_vals[0] = v;
                }
            }
        }
    }
    if !any_nonzero {
        data_min = if is_log { 1.0 } else { 0.0 };
        data_max = 10.0;
    }

    let y_domain = cfg.y_domain.sanitize();
    let y_tick_count = cfg.effective_y_ticks();
    let max_chars = max_label_chars.clamp(8, 18);
    let max_pad_l = (w * 0.42).clamp(64.0, 138.0);
    let pad_l = ((max_chars as f64 * 6.8) + 16.0).clamp(64.0_f64.min(max_pad_l), max_pad_l);

    let (x_scale, ticks) = if let YScaleKind::Log { base } = cfg.y_scale {
        let b = if base.is_finite() && base > 1.0 { base } else { 10.0 };
        let safe_pos_min = if pos_min.is_finite() && pos_min > 0.0 { pos_min } else { 1.0 };
        let base_lo = y_domain.min.map_or_else(
            || (safe_pos_min / b).max(f64::MIN_POSITIVE),
            |m| if m > 0.0 { m } else { 1e-6 },
        );
        let fallback_hi = {
            let s = base_lo * b;
            if s.is_finite() && s > base_lo { s } else { f64::MAX }
        };
        let min_hi = {
            let s = base_lo * 1.01;
            if s.is_finite() && s > base_lo { s } else { f64::MAX }
        };
        let raw_hi = y_domain.max.unwrap_or_else(|| data_max.max(fallback_hi));
        let base_hi =
            if raw_hi.is_finite() && raw_hi > base_lo { raw_hi.max(min_hi) } else { min_hi };
        let probe = Scale::Log {
            base: b,
            domain_min: base_lo,
            domain_max: base_hi,
            range_start: pad_l,
            range_end: w - 16.0,
        };
        let (scale, t) = if y_domain.is_constrained() {
            (probe, probe.ticks_in_domain(y_tick_count))
        } else {
            let t = probe.ticks(y_tick_count);
            let snap_lo = t.first().copied().unwrap_or(base_lo);
            let snap_floor = {
                let s = snap_lo * 1.01;
                if s.is_finite() && s > snap_lo { s } else { f64::MAX }
            };
            let snap_hi = t.last().copied().unwrap_or(base_hi).max(snap_floor);
            (
                Scale::Log {
                    base: b,
                    domain_min: snap_lo,
                    domain_max: snap_hi,
                    range_start: pad_l,
                    range_end: w - 16.0,
                },
                t,
            )
        };
        (scale, t)
    } else {
        let raw_min = y_domain.min.unwrap_or(data_min);
        let raw_max = y_domain.max.unwrap_or(data_max);
        let nice = nice_ticks(raw_min, raw_max, y_tick_count);
        let domain_min = y_domain.min.unwrap_or_else(|| nice.first().copied().unwrap_or(data_min));
        let raw_domain_max =
            y_domain.max.unwrap_or_else(|| nice.last().copied().unwrap_or(data_max));
        let domain_max = if raw_domain_max <= domain_min {
            let cand = domain_min + (domain_min.abs() * 1e-6).max(f64::MIN_POSITIVE * 1e6);
            if cand.is_finite() { cand } else { f64::MAX }
        } else {
            raw_domain_max
        };
        let sc = Scale::Linear { domain_min, domain_max, range_start: pad_l, range_end: w - 16.0 };
        let t = if y_domain.is_constrained() { sc.ticks_in_domain(y_tick_count) } else { nice };
        (sc, t)
    };

    let (domain_min, domain_max) = x_scale.domain();
    let pad_r = if cfg.show_labels && n <= 24 {
        let max_pad_r = (w * 0.25).clamp(48.0, 112.0);
        let mut probe_vals = vec![domain_min, domain_max];
        probe_vals.extend_from_slice(&sample_vals);
        estimate_axis_pad(&probe_vals, |v| format_opt(cfg.y_formatter.as_ref(), v), 48.0, max_pad_r)
    } else {
        16.0
    };
    let has_x_title = cfg.x_axis_title.as_deref().is_some_and(|t| !t.is_empty());
    let has_y_title = cfg.y_axis_title.as_deref().is_some_and(|t| !t.is_empty());
    let pad_t = if cfg.show_axes && has_y_title { 32.0 } else { 14.0 };
    let pad_b = if cfg.show_axes { if has_x_title { 44.0 } else { 28.0 } } else { 12.0 };
    let plot_w = (w - pad_l - pad_r).max(40.0);
    let plot_h = (h - pad_t - pad_b).max(40.0);

    let x_scale = match x_scale {
        Scale::Log { base, domain_min, domain_max, .. } => Scale::Log {
            base,
            domain_min,
            domain_max,
            range_start: pad_l,
            range_end: pad_l + plot_w,
        },
        _ => {
            Scale::Linear { domain_min, domain_max, range_start: pad_l, range_end: pad_l + plot_w }
        }
    };
    let zero_x = if is_log { pad_l } else { x_scale.map(0.0).clamp(pad_l, pad_l + plot_w) };

    let mut ops = Vec::with_capacity(
        n * 3 + ticks.len() * 2 + cfg.reference_bands.len() * 2 + cfg.reference_lines.len() * 2,
    );
    let mut hit_buckets = Vec::with_capacity(n);

    for band in &cfg.reference_bands {
        if !band.from.is_finite() || !band.to.is_finite() {
            continue;
        }
        let xa = x_scale.map(band.from).clamp(pad_l, pad_l + plot_w);
        let xb = x_scale.map(band.to).clamp(pad_l, pad_l + plot_w);
        let x_left = xa.min(xb);
        let bw = (xa - xb).abs();
        let d = rect_path(x_left, pad_t, bw, pad_t + plot_h);
        if d.is_empty() {
            continue;
        }
        let col = band.color.as_deref().unwrap_or("#6366f1");
        ops.push(SceneOp::Path {
            d,
            fill: Paint::color(col),
            fill_opacity: band.opacity,
            stroke: Paint::None,
            stroke_width: 0.0,
        });
        if let Some(ref lbl) = band.label
            && !lbl.is_empty()
        {
            ops.push(SceneOp::Text {
                x: x_left + bw - 4.0,
                y: pad_t + 12.0,
                text: lbl.clone(),
                align: TextAlign::End,
                kind: TextKind::Axis,
            });
        }
    }

    for (ti, &t) in ticks.iter().enumerate() {
        let x = x_scale.map(t);
        if cfg.show_grid {
            ops.push(SceneOp::Line {
                x1: x,
                y1: pad_t,
                x2: x,
                y2: pad_t + plot_h,
                stroke: if t == 0.0 || (is_log && ti == 0) {
                    Paint::GridStrong
                } else {
                    Paint::Grid
                },
                stroke_width: 1.0,
                dashed: t != 0.0 && ti > 0,
            });
        }
        if cfg.show_axes {
            let tick_y = if has_x_title { h - 24.0 } else { h - 8.0 };
            ops.push(SceneOp::Text {
                x,
                y: tick_y,
                text: format_opt(cfg.y_formatter.as_ref(), t),
                align: TextAlign::Middle,
                kind: TextKind::Axis,
            });
        }
    }

    marks::emit_horizontal_marks(
        &marks::HBarMarkCtx {
            series: s,
            n,
            w,
            pad_l,
            pad_t,
            plot_w,
            plot_h,
            zero_x,
            domain_min,
            is_log,
            x_scale: &x_scale,
            cfg,
        },
        raw_idx_of,
        &mut ops,
        &mut hit_buckets,
    );

    if cfg.show_axes {
        emit_axis_titles(cfg, pad_l, plot_w, pad_t, h, &mut ops);
    }

    SceneIr {
        width: w,
        height: h,
        plot_box: PlotBox { x: pad_l, y: pad_t, w: plot_w, h: plot_h },
        ops,
        gradients: Vec::new(),
        hit_buckets,
        hit_mode: HitMode::CartesianY,
        stats: SceneStats { source_spans, ..SceneStats::default() },
        formatter: cfg.y_formatter.clone(),
        y2_formatter: None,
        x_scale: Some(x_scale),
        y_scale: None,
        y2_scale: None,
        clip_marks: y_domain.is_constrained(),
        warnings: Vec::new(),
    }
}
