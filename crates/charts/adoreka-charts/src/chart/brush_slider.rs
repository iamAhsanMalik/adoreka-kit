//! Accessible headless brush-range slider (`chart::BrushSlider`) controlling zoom/pan
//! windows on Cartesian charts.

use adoreka_charts_core::{ChartData, ChartKind, HitMode, SceneConfig, resolve_brush_labels};
use dioxus::prelude::*;

use crate::chart::context::{ChartContext, use_chart};

fn resolve_slider_labels(ctx: &ChartContext, range: (usize, usize)) -> Option<(String, String)> {
    let cur_kind = *ctx.kind.read();
    let cfg = SceneConfig::new(cur_kind)
        .with_x_scale(*ctx.x_scale.read())
        .with_join_by_label(*ctx.join_by_label.read())
        .with_join_duplicate_policy(*ctx.join_duplicate_policy.read())
        .with_brush_range(Some(range));
    let hidden = ctx.hidden_series.read();
    if cur_kind == ChartKind::Candlestick {
        let candles = ctx.candles.read();
        return resolve_brush_labels(ChartData::Candles(&candles), &hidden, &cfg);
    }
    let num = ctx.numeric_series.read();
    if !num.is_empty() {
        return resolve_brush_labels(ChartData::NumericOwned(&num), &hidden, &cfg);
    }
    let cat = ctx.categorical_series.read();
    if !cat.is_empty() {
        return resolve_brush_labels(ChartData::CategoricalOwned(&cat), &hidden, &cfg);
    }
    let series = ctx.series.read();
    resolve_brush_labels(ChartData::Series(&series), &hidden, &cfg)
}

fn format_brush_valuetext(role: &str, idx: usize, total: usize, label: Option<&str>) -> String {
    match label.map(str::trim).filter(|l| !l.is_empty() && *l != idx.to_string()) {
        Some(lbl) => format!("{role}: {lbl} ({} of {total})", idx + 1),
        None => format!("{role} index {} of {total}", idx + 1),
    }
}

/// Headless dual-range scrubber for adjusting the active `chart::Root` brush window.
#[component]
pub fn BrushSlider(
    #[props(default)] class: String,
    #[props(default = true)] show_reset: bool,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_chart();
    if !*ctx.brush_enabled.read() {
        return rsx! {};
    }
    let scene = ctx.scene.read();
    let total = ctx.raw_dataset_len();
    if total < 3 || !matches!(scene.hit_mode, HitMode::CartesianX | HitMode::Cartesian2D) {
        return rsx! {};
    }
    let max_idx = total - 1;
    let active = *ctx.brush_range.read();
    let (lo, hi) = active.map_or((0, max_idx), |(l, h)| {
        let a = l.min(max_idx);
        let b = h.min(max_idx);
        if a <= b { (a, b) } else { (b, a) }
    });
    let labels = resolve_slider_labels(&ctx, (lo, hi));
    let start_label = labels.as_ref().map(|(s, _)| s.as_str());
    let end_label = labels.as_ref().map(|(_, e)| e.as_str());
    let start_valuetext = format_brush_valuetext("Start", lo, total, start_label);
    let end_valuetext = format_brush_valuetext("End", hi, total, end_label);
    let denom = max_idx.max(1) as f64;
    let lo_pct = (lo as f64 / denom) * 100.0;
    let w_pct = ((hi.saturating_sub(lo)) as f64 / denom) * 100.0;
    let window_style = format!("left:{lo_pct:.2}%;width:{w_pct:.2}%;");

    rsx! {
        div {
            "data-chart-brush-slider": "",
            "data-zoomed": if active.is_some() { "true" } else { "false" },
            class: "{class}",
            ..attributes,
            div { "data-chart-brush-track": "",
                div { "data-chart-brush-window": "", style: "{window_style}" }
            }
            div { "data-chart-brush-inputs": "",
                input {
                    r#type: "range",
                    min: "0",
                    max: "{max_idx}",
                    step: "1",
                    value: "{lo}",
                    "aria-label": "Brush range start",
                    "aria-valuetext": "{start_valuetext}",
                    oninput: move |evt| {
                        let live_max = ctx.raw_dataset_len().saturating_sub(1);
                        if live_max < 2 {
                            return;
                        }
                        if let Ok(next_lo) = evt.value().parse::<usize>() {
                            let cur_hi = (*ctx.brush_range.peek())
                                .map_or(live_max, |(_, h)| h.min(live_max));
                            let clamped_lo = next_lo.min(cur_hi.saturating_sub(1));
                            ctx.set_brush_range_raw(Some((clamped_lo, cur_hi)));
                        }
                    },
                }
                input {
                    r#type: "range",
                    min: "0",
                    max: "{max_idx}",
                    step: "1",
                    value: "{hi}",
                    "aria-label": "Brush range end",
                    "aria-valuetext": "{end_valuetext}",
                    oninput: move |evt| {
                        let live_max = ctx.raw_dataset_len().saturating_sub(1);
                        if live_max < 2 {
                            return;
                        }
                        if let Ok(next_hi) = evt.value().parse::<usize>() {
                            let cur_lo = (*ctx.brush_range.peek())
                                .map_or(0, |(l, _)| l.min(live_max));
                            let min_hi = cur_lo.saturating_add(1).min(live_max);
                            let clamped_hi = next_hi.clamp(min_hi, live_max);
                            ctx.set_brush_range_raw(Some((cur_lo, clamped_hi)));
                        }
                    },
                }
                if show_reset && active.is_some() {
                    button {
                        r#type: "button",
                        "data-chart-brush-reset": "",
                        onclick: move |_| ctx.reset_zoom(),
                        "Reset zoom"
                    }
                }
            }
        }
    }
}
