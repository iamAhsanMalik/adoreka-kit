//! Accessible headless brush-range slider (`chart::BrushSlider`) controlling zoom/pan
//! windows on Cartesian charts.

use adoreka_charts_core::HitMode;
use dioxus::prelude::*;

use crate::chart::context::use_chart;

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
    let (lo, hi) = active.map_or((0, max_idx), |(l, h)| (l.min(max_idx), h.min(max_idx)));
    let start_valuetext = format!("Start index {} of {}", lo + 1, total);
    let end_valuetext = format!("End index {} of {}", hi + 1, total);
    let denom = max_idx.max(1) as f64;
    let lo_pct = (lo as f64 / denom) * 100.0;
    let w_pct = ((hi.saturating_sub(lo)) as f64 / denom) * 100.0;
    let window_style = format!(
        "position:absolute;top:0;bottom:0;left:{lo_pct:.2}%;width:{w_pct:.2}%;background:var(--dx-accent, #6366f1);opacity:0.28;border-radius:4px;pointer-events:none;"
    );

    rsx! {
        div {
            "data-chart-brush-slider": "",
            "data-zoomed": if active.is_some() { "true" } else { "false" },
            class: "{class}",
            ..attributes,
            div {
                "data-chart-brush-track": "",
                style: "position:relative;height:8px;border-radius:4px;background:var(--dx-chart-grid, rgba(148,163,184,0.25));margin-bottom:6px;",
                div { "data-chart-brush-window": "", style: "{window_style}" }
            }
            div {
                "data-chart-brush-inputs": "",
                style: "display:flex;align-items:center;gap:8px;flex-wrap:wrap;",
                input {
                    r#type: "range",
                    min: "0",
                    max: "{max_idx}",
                    value: "{lo}",
                    "aria-label": "Brush range start",
                    "aria-valuetext": "{start_valuetext}",
                    style: "flex:1;min-width:90px;",
                    oninput: move |evt| {
                        if let Ok(next_lo) = evt.value().parse::<usize>() {
                            let cur_hi = (*ctx.brush_range.peek()).map_or(max_idx, |(_, h)| h.min(max_idx));
                            let clamped_lo = next_lo.min(cur_hi.saturating_sub(1));
                            ctx.set_brush_range_raw(Some((clamped_lo, cur_hi)));
                        }
                    },
                }
                input {
                    r#type: "range",
                    min: "0",
                    max: "{max_idx}",
                    value: "{hi}",
                    "aria-label": "Brush range end",
                    "aria-valuetext": "{end_valuetext}",
                    style: "flex:1;min-width:90px;",
                    oninput: move |evt| {
                        if let Ok(next_hi) = evt.value().parse::<usize>() {
                            let cur_lo = (*ctx.brush_range.peek()).map_or(0, |(l, _)| l.min(max_idx));
                            let clamped_hi = next_hi.clamp(cur_lo.saturating_add(1), max_idx);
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
