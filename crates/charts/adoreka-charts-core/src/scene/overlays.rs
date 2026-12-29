//! Shared axis scale/padding helpers and reference band/line overlay rendering
//! for Cartesian and Candlestick scenes.

use crate::data::YAxisSide;
use crate::math::{nice_ticks, rect_path};

use super::config::SceneConfig;
use super::ir::{Paint, PlotBox, SceneOp, TextAlign, TextKind};
use super::scale::{ReferenceAxis, ReferenceBand, ReferenceLine, Scale, ScaleDomain, YScaleKind};

#[inline]
fn safe_log_upper(lo: f64, hi: f64) -> f64 {
    let min_hi = lo * 1.01;
    let floor = if min_hi.is_finite() && min_hi > lo { min_hi } else { f64::MAX };
    if hi.is_finite() && hi > lo { hi.max(floor) } else { floor }
}

/// Builds a linear or logarithmic Y-axis [`Scale`] and its tick positions, sanitizing
/// `domain` so `NaN`, `±Infinity`, or inverted bounds never poison scale math.
pub(crate) fn build_y_scale(
    scale_kind: YScaleKind,
    domain: ScaleDomain,
    auto_min: f64,
    auto_max: f64,
    is_bar: bool,
    is_expanded: bool,
    pad_t: f64,
    plot_h: f64,
    tick_count: usize,
) -> (Scale, Vec<f64>) {
    let target_ticks = tick_count.clamp(2, 12);
    let domain = domain.sanitize();
    let safe_auto_min = if auto_min.is_finite() { auto_min } else { 0.0 };
    let safe_auto_max = if auto_max.is_finite() { auto_max } else { safe_auto_min + 10.0 };
    let raw_min = domain.min.unwrap_or(safe_auto_min);
    let raw_max = domain.max.unwrap_or(safe_auto_max);

    let scale = match scale_kind {
        YScaleKind::Log { base } if !is_expanded => {
            let b = if base.is_finite() && base > 1.0 { base } else { 10.0 };
            let base_lo = if raw_min > 0.0 {
                if is_bar && domain.min.is_none() {
                    (raw_min / b).max(f64::MIN_POSITIVE)
                } else {
                    raw_min
                }
            } else {
                1.0
            };
            let (d_min, d_max) = if let (Some(lo_f), Some(hi_f)) = (domain.min, domain.max) {
                let d_lo = if lo_f > 0.0 { lo_f } else { 1e-6 };
                let d_hi = safe_log_upper(d_lo, hi_f);
                (d_lo, d_hi)
            } else {
                let probe_hi = safe_log_upper(base_lo, raw_max);
                let probe = Scale::Log {
                    base: b,
                    domain_min: base_lo,
                    domain_max: probe_hi,
                    range_start: pad_t + plot_h,
                    range_end: pad_t,
                };
                let t = probe.ticks(target_ticks);
                let d_lo = domain.min.map_or_else(
                    || t.first().copied().unwrap_or(base_lo),
                    |m| if m > 0.0 { m } else { 1e-6 },
                );
                let d_hi = safe_log_upper(
                    d_lo,
                    domain.max.unwrap_or_else(|| t.last().copied().unwrap_or(probe_hi)),
                );
                (d_lo, d_hi)
            };
            Scale::Log {
                base: b,
                domain_min: d_min,
                domain_max: d_max,
                range_start: pad_t + plot_h,
                range_end: pad_t,
            }
        }
        _ => {
            let t = nice_ticks(raw_min, raw_max, target_ticks);
            let y_min = domain.min.unwrap_or_else(|| t.first().copied().unwrap_or(0.0));
            let raw_y_max = domain.max.unwrap_or_else(|| t.last().copied().unwrap_or(10.0));
            let y_max = if raw_y_max <= y_min {
                let cand = y_min + (y_min.abs() * 1e-6).max(f64::MIN_POSITIVE * 1e6);
                if cand.is_finite() { cand } else { f64::MAX }
            } else {
                raw_y_max
            };
            let sc = Scale::Linear {
                domain_min: y_min,
                domain_max: y_max,
                range_start: pad_t + plot_h,
                range_end: pad_t,
            };
            let ticks = if domain.is_constrained() { sc.ticks_in_domain(target_ticks) } else { t };
            return (sc, ticks);
        }
    };

    let ticks = if domain.is_constrained() {
        scale.ticks_in_domain(target_ticks)
    } else {
        scale.ticks(target_ticks)
    };
    (scale, ticks)
}

/// Estimates dynamic horizontal axis gutter width from formatted tick labels so long formatted
/// values (e.g. `RM 1,250,000`) do not clip at the SVG/Canvas edges.
pub(crate) fn estimate_axis_pad(
    ticks: &[f64],
    fmt: impl Fn(f64) -> String,
    min_pad: f64,
    max_pad: f64,
) -> f64 {
    let max_chars = ticks.iter().map(|&t| fmt(t).chars().count()).max().unwrap_or(4);
    ((max_chars as f64) * 6.4 + 16.0).clamp(min_pad.min(max_pad), max_pad)
}

#[inline]
fn pick_scale<'a>(side: YAxisSide, y_scale: &'a Scale, y2_scale: Option<&'a Scale>) -> &'a Scale {
    match side {
        YAxisSide::Right => y2_scale.unwrap_or(y_scale),
        YAxisSide::Left => y_scale,
    }
}

/// Appends shaded horizontal target bands (`ReferenceBand`) onto `ops`, clipped strictly
/// to `plot_box` and respecting each band's assigned `y_axis` (falling back to `y_scale`).
pub(crate) fn render_reference_bands(
    bands: &[ReferenceBand],
    plot_box: PlotBox,
    y_scale: &Scale,
    y2_scale: Option<&Scale>,
    ops: &mut Vec<SceneOp>,
) {
    let min_y = plot_box.y;
    let max_y = plot_box.y + plot_box.h;

    for band in bands {
        if band.axis == ReferenceAxis::X || !band.from.is_finite() || !band.to.is_finite() {
            continue;
        }
        let scale = pick_scale(band.y_axis, y_scale, y2_scale);
        let y_a = scale.map(band.from);
        let y_b = scale.map(band.to);
        if !y_a.is_finite() || !y_b.is_finite() {
            continue;
        }
        let y_top = y_a.min(y_b).clamp(min_y, max_y);
        let y_bot = y_a.max(y_b).clamp(min_y, max_y);
        let d = rect_path(plot_box.x, y_top, plot_box.w, y_bot);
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
                x: plot_box.x + plot_box.w - 6.0,
                y: (y_top + 12.0).min(y_bot - 2.0).max(min_y + 10.0),
                text: lbl.clone(),
                align: TextAlign::End,
                kind: TextKind::Axis,
            });
        }
    }
}

/// Appends horizontal threshold lines (`ReferenceLine`) onto `ops`, skipping non-finite or
/// out-of-range values and respecting each line's assigned `y_axis` (falling back to `y_scale`).
pub(crate) fn render_reference_lines(
    lines: &[ReferenceLine],
    plot_box: PlotBox,
    y_scale: &Scale,
    y2_scale: Option<&Scale>,
    ops: &mut Vec<SceneOp>,
) {
    let min_y = plot_box.y;
    let max_y = plot_box.y + plot_box.h;

    for rl in lines {
        if rl.axis == ReferenceAxis::X || !rl.value.is_finite() {
            continue;
        }
        let scale = pick_scale(rl.y_axis, y_scale, y2_scale);
        let ry = scale.map(rl.value);
        if !ry.is_finite() || ry < min_y - 1.0 || ry > max_y + 1.0 {
            continue;
        }
        let col = rl.color.as_deref().unwrap_or("#f59e0b");
        ops.push(SceneOp::Line {
            x1: plot_box.x,
            y1: ry,
            x2: plot_box.x + plot_box.w,
            y2: ry,
            stroke: Paint::color(col),
            stroke_width: 1.5,
            dashed: rl.dashed,
        });
        if let Some(ref lbl) = rl.label
            && !lbl.is_empty()
        {
            let align =
                if rl.y_axis == YAxisSide::Right { TextAlign::Start } else { TextAlign::End };
            let lx = if rl.y_axis == YAxisSide::Right {
                plot_box.x + 6.0
            } else {
                plot_box.x + plot_box.w - 4.0
            };
            ops.push(SceneOp::Text {
                x: lx,
                y: (ry - 5.0).max(min_y + 10.0),
                text: lbl.clone(),
                align,
                kind: TextKind::Axis,
            });
        }
    }
}

/// Appends shaded vertical X-axis target bands (`ReferenceAxis::X`), clipped strictly to `plot_box`.
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
pub(crate) fn render_x_reference_bands(
    bands: &[ReferenceBand],
    plot_box: PlotBox,
    x_scale: &Scale,
    ops: &mut Vec<SceneOp>,
) {
    let min_x = plot_box.x;
    let max_x = plot_box.x + plot_box.w;

    for band in bands {
        if band.axis != ReferenceAxis::X || !band.from.is_finite() || !band.to.is_finite() {
            continue;
        }
        let x_a = x_scale.map(band.from);
        let x_b = x_scale.map(band.to);
        if !x_a.is_finite() || !x_b.is_finite() {
            continue;
        }
        let x_lo = x_a.min(x_b).clamp(min_x, max_x);
        let x_hi = x_a.max(x_b).clamp(min_x, max_x);
        let d = rect_path(x_lo, plot_box.y, (x_hi - x_lo).max(0.0), plot_box.y + plot_box.h);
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
                x: f64::midpoint(x_lo, x_hi),
                y: plot_box.y + 12.0,
                text: lbl.clone(),
                align: TextAlign::Middle,
                kind: TextKind::Axis,
            });
        }
    }
}

/// Appends vertical X-axis threshold lines (`ReferenceAxis::X`), skipping out-of-range values.
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
pub(crate) fn render_x_reference_lines(
    lines: &[ReferenceLine],
    plot_box: PlotBox,
    x_scale: &Scale,
    ops: &mut Vec<SceneOp>,
) {
    let min_x = plot_box.x;
    let max_x = plot_box.x + plot_box.w;

    for rl in lines {
        if rl.axis != ReferenceAxis::X || !rl.value.is_finite() {
            continue;
        }
        let rx = x_scale.map(rl.value);
        if !rx.is_finite() || rx < min_x - 1.0 || rx > max_x + 1.0 {
            continue;
        }
        let col = rl.color.as_deref().unwrap_or("#f59e0b");
        ops.push(SceneOp::Line {
            x1: rx,
            y1: plot_box.y,
            x2: rx,
            y2: plot_box.y + plot_box.h,
            stroke: Paint::color(col),
            stroke_width: 1.5,
            dashed: rl.dashed,
        });
        if let Some(ref lbl) = rl.label
            && !lbl.is_empty()
        {
            ops.push(SceneOp::Text {
                x: (rx + 4.0).min(max_x - 4.0),
                y: plot_box.y + 12.0,
                text: lbl.clone(),
                align: TextAlign::Start,
                kind: TextKind::Axis,
            });
        }
    }
}

/// Appends optional X, primary Y, and secondary Y axis titles onto `ops`.
#[cfg(any(feature = "cartesian", feature = "candlestick"))]
pub(crate) fn emit_axis_titles(
    cfg: &SceneConfig,
    pad_l: f64,
    plot_w: f64,
    pad_t: f64,
    h: f64,
    ops: &mut Vec<SceneOp>,
) {
    let items = [
        (&cfg.x_axis_title, pad_l + plot_w * 0.5, h - 6.0, TextAlign::Middle),
        (&cfg.y_axis_title, pad_l, (pad_t - 8.0).max(11.0), TextAlign::Start),
        (&cfg.y2_axis_title, pad_l + plot_w, (pad_t - 8.0).max(11.0), TextAlign::End),
    ];
    for (title_opt, x, y, align) in items {
        if let Some(title) = title_opt
            && !title.is_empty()
        {
            ops.push(SceneOp::Text { x, y, text: title.clone(), align, kind: TextKind::Axis });
        }
    }
}
