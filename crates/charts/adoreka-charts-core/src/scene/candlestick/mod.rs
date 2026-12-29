//! Candlestick & OHLC Bar scene builder with brush-before-aggregation zoom, `u128` bucket math,
//! `Log` Y-scale & `Linear`/`Time` X-scale support, optional synchronized lower Volume pane,
//! technical-indicator overlay `ChartSeries` lines (SMA, EMA, Bollinger Bands), and shared overlays.

mod marks;
mod ohlc;

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::data::{Candle, ChartSeries};
use crate::math::build_curve_path;

use super::layout::{
    build_x_scale_and_slot, compute_brush_window, emit_x_axis_ticks, emit_y_grid_and_ticks,
    resolve_continuous_x,
};
use super::overlays::{
    build_y_scale, emit_axis_titles, estimate_axis_pad, render_reference_bands,
    render_reference_lines, render_x_reference_bands, render_x_reference_lines,
};
use super::{
    HitMode, Paint, PlotBox, SceneConfig, SceneIr, SceneOp, SceneStats, YScaleKind, empty_scene,
    format_opt, resolve_downsample_cap,
};
use marks::{CandleMarkCtx, emit_candle_marks};
use ohlc::{
    aggregate_candles_ohlc, align_auxiliary_series, candle_y_bounds, clip_polyline_to_y,
    resolve_overlay_color,
};

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_candlestick_scene(
    candles: &[Candle],
    overlays: &[ChartSeries],
    hidden_series: &BTreeSet<String>,
    w: f64,
    h: f64,
    cfg: &SceneConfig,
) -> SceneIr {
    if candles.is_empty() {
        return empty_scene(w, h, HitMode::CartesianX);
    }

    let y_domain = cfg.y_domain.sanitize();
    let x_domain = cfg.x_domain.sanitize();
    let cont_x = resolve_continuous_x(candles.len(), cfg.x_scale, None, |i| &candles[i].label);
    let warnings = cont_x.warning.into_iter().collect();

    let (base_offset, brushed_len, remapped) = compute_brush_window(candles.len(), cfg.brush_range);
    let ordered_buf: Vec<Candle>;
    let sliced: &[Candle] = if let Some(ref ord) = cont_x.order {
        ordered_buf = ord[base_offset..base_offset + brushed_len]
            .iter()
            .map(|&i| candles[i].clone())
            .collect();
        &ordered_buf
    } else if remapped {
        &candles[base_offset..base_offset + brushed_len]
    } else {
        candles
    };
    let brushed_x: Option<&[f64]> =
        cont_x.sorted_x.as_deref().map(|xs| &xs[base_offset..base_offset + brushed_len]);

    let plot_w_est = (w - if cfg.show_axes { 64.0 } else { 30.0 }).max(40.0);
    let agg_target = resolve_downsample_cap(
        cfg.downsample_mode,
        cfg.max_points,
        plot_w_est,
        sliced.len(),
        true,
        1,
    );

    let (agg_owned, source_spans): (Option<Vec<Candle>>, Vec<(usize, usize)>) =
        if let Some(cap) = agg_target {
            let (agg, spans) = aggregate_candles_ohlc(sliced, cap, base_offset);
            (Some(agg), spans)
        } else if remapped {
            let spans = (0..sliced.len()).map(|k| (base_offset + k, base_offset + k)).collect();
            (None, spans)
        } else {
            (None, Vec::new())
        };

    let active_candles: &[Candle] = agg_owned.as_deref().unwrap_or(sliced);
    let active_x_owned: Option<Vec<f64>> = if agg_target.is_some() {
        brushed_x.map(|xs| {
            source_spans
                .iter()
                .map(|&(lo, _)| xs[lo.saturating_sub(base_offset).min(xs.len() - 1)])
                .collect()
        })
    } else {
        None
    };
    let active_x: Option<&[f64]> = active_x_owned.as_deref().or(brushed_x);

    let n = active_candles.len();
    if n == 0 {
        return empty_scene(w, h, HitMode::CartesianX);
    }

    let agg_spans_opt = agg_target.map(|_| source_spans.as_slice());

    let active_volumes: Vec<f64> = if cfg.candle_volumes.is_empty() {
        Vec::new()
    } else {
        align_auxiliary_series(
            candles.len(),
            |raw_i| cfg.candle_volumes.get(raw_i).copied().unwrap_or(f64::NAN),
            cont_x.order.as_deref(),
            base_offset,
            brushed_len,
            agg_spans_opt,
            true,
        )
    };
    let max_vol = active_volumes
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .fold(0.0_f64, f64::max);
    let has_volume_pane = max_vol > 0.0;

    let visible_overlays: Vec<(Arc<str>, Arc<str>, Vec<f64>)> = overlays
        .iter()
        .enumerate()
        .filter(|(_, s)| !hidden_series.contains(&s.name))
        .map(|(idx, s)| {
            let col = Arc::from(resolve_overlay_color(&cfg.palette, s.color.as_deref(), idx));
            let vals = align_auxiliary_series(
                candles.len(),
                |raw_i| s.points.get(raw_i).map_or(f64::NAN, |p| p.value),
                cont_x.order.as_deref(),
                base_offset,
                brushed_len,
                agg_spans_opt,
                false,
            );
            (Arc::from(s.name.as_str()), col, vals)
        })
        .collect();

    let overlay_value_slices: Vec<Vec<f64>> =
        visible_overlays.iter().map(|(_, _, vals)| vals.clone()).collect();

    let is_log_y = matches!(cfg.y_scale, YScaleKind::Log { .. });
    let (auto_min, auto_max) = candle_y_bounds(active_candles, &overlay_value_slices, is_log_y);
    let has_x_title = cfg.x_axis_title.as_deref().is_some_and(|t| !t.is_empty());
    let has_y_title = cfg.y_axis_title.as_deref().is_some_and(|t| !t.is_empty())
        || cfg.y2_axis_title.as_deref().is_some_and(|t| !t.is_empty());
    let pad_t = if cfg.show_axes && has_y_title { 32.0 } else { 20.0 };
    let pad_b = if cfg.show_axes { if has_x_title { 44.0 } else { 28.0 } } else { 10.0 };
    let total_plot_h = (h - pad_t - pad_b).max(30.0);

    let (price_h, vol_pane): (f64, Option<(f64, f64)>) = if has_volume_pane && total_plot_h >= 72.0
    {
        let gap = 10.0;
        let vh = (total_plot_h * 0.22).clamp(16.0, 64.0);
        let ph = (total_plot_h - vh - gap).max(24.0);
        (ph, Some((pad_t + ph + gap, vh)))
    } else {
        (total_plot_h, None)
    };

    let (y_scale, ticks) = build_y_scale(
        cfg.y_scale,
        y_domain,
        auto_min,
        auto_max,
        false,
        false,
        pad_t,
        price_h,
        cfg.effective_y_ticks(),
    );

    let max_gutter = (w * 0.22).clamp(48.0, 88.0);
    let pad_l = if cfg.show_axes {
        estimate_axis_pad(&ticks, |t| format_opt(cfg.y_formatter.as_ref(), t), 48.0, max_gutter)
    } else {
        14.0
    };
    let pad_r = 16.0;
    let plot_w = (w - pad_l - pad_r).max(40.0);

    let (x_scale, slot_w) =
        build_x_scale_and_slot(cont_x.kind, active_x, x_domain, n, pad_l, plot_w, true, true);
    let x_at = |i: usize| match active_x {
        Some(xs) => x_scale.map(xs[i]),
        None => x_scale.map(i as f64),
    };
    let plot_box = PlotBox { x: pad_l, y: pad_t, w: plot_w, h: total_plot_h };
    let price_box = PlotBox { x: pad_l, y: pad_t, w: plot_w, h: price_h };

    let mut ops = Vec::with_capacity(
        ticks.len() * 2
            + n * 5
            + visible_overlays.len()
            + cfg.reference_bands.len() * 2
            + cfg.reference_lines.len() * 2,
    );
    let mut hit_buckets = Vec::with_capacity(n);

    render_reference_bands(&cfg.reference_bands, price_box, &y_scale, None, &mut ops);
    render_x_reference_bands(&cfg.reference_bands, price_box, &x_scale, &mut ops);
    emit_y_grid_and_ticks(
        &mut ops,
        &y_scale,
        &ticks,
        pad_l,
        plot_w,
        cfg.show_grid,
        cfg.show_axes,
        false,
        !y_domain.is_constrained(),
        cfg,
    );
    if let Some((vol_top, _)) = vol_pane {
        let div_y = vol_top - 5.0;
        ops.push(SceneOp::Line {
            x1: pad_l,
            y1: div_y,
            x2: pad_l + plot_w,
            y2: div_y,
            stroke: Paint::Grid,
            stroke_width: 1.0,
            dashed: false,
        });
    }
    if cfg.show_axes {
        let tick_y = if has_x_title { h - 24.0 } else { h - 8.0 };
        emit_x_axis_ticks(
            &mut ops,
            &x_scale,
            n,
            plot_w,
            tick_y,
            false,
            cfg.x_formatter.as_ref(),
            x_at,
            |i| active_candles[i].label.clone(),
        );
    }

    let mctx = CandleMarkCtx {
        cfg,
        y_scale: &y_scale,
        pad_t,
        price_h,
        slot_w,
        vol_pane,
        max_vol,
        active_volumes: &active_volumes,
        visible_overlays: &visible_overlays,
    };
    emit_candle_marks(active_candles, &mctx, x_at, &mut ops, &mut hit_buckets);

    let price_bot = pad_t + price_h;
    for (_, col, vals) in &visible_overlays {
        let pts: Vec<(f64, f64)> = (0..n)
            .map(|i| {
                let v = vals.get(i).copied().unwrap_or(f64::NAN);
                if v.is_finite() { (x_at(i), y_scale.map(v)) } else { (x_at(i), f64::NAN) }
            })
            .collect();
        let needs_y_clip = (vol_pane.is_some() || y_domain.is_constrained())
            && pts.iter().any(|&(_, y)| y.is_finite() && (y < pad_t || y > price_bot));
        let clipped_buf;
        let active_pts = if needs_y_clip {
            clipped_buf = clip_polyline_to_y(&pts, pad_t, price_bot);
            clipped_buf.as_slice()
        } else {
            pts.as_slice()
        };
        let d = build_curve_path(active_pts, cfg.curve);
        if !d.is_empty() {
            ops.push(SceneOp::Path {
                d,
                fill: Paint::None,
                fill_opacity: 0.0,
                stroke: Paint::Color(Arc::clone(col)),
                stroke_width: 1.6,
            });
        }
    }

    render_reference_lines(&cfg.reference_lines, price_box, &y_scale, None, &mut ops);
    render_x_reference_lines(&cfg.reference_lines, price_box, &x_scale, &mut ops);
    if cfg.show_axes {
        emit_axis_titles(cfg, pad_l, plot_w, pad_t, h, &mut ops);
    }

    SceneIr {
        width: w,
        height: h,
        plot_box,
        ops,
        gradients: Vec::new(),
        hit_buckets,
        hit_mode: HitMode::CartesianX,
        stats: SceneStats { source_spans, ..SceneStats::default() },
        formatter: cfg.y_formatter.clone(),
        y2_formatter: None,
        x_scale: Some(x_scale),
        y_scale: Some(y_scale),
        y2_scale: None,
        clip_marks: y_domain.is_constrained() || x_domain.is_constrained(),
        warnings,
    }
}
