//! Isolated reactive overlay component for hover crosshairs, pinned click-to-highlight
//! selection bands/arcs/halos, drag-brush preview windows, and idle peak callouts.

use std::rc::Rc;

use adoreka_charts_core::{
    HitBucket, HitMode, PeakCallout, SceneIr, compute_peak_callout, donut_arc_path,
};
use dioxus::prelude::*;

use crate::chart::context::use_chart;

#[component]
pub(crate) fn ChartHoverOverlay() -> Element {
    let ctx = use_chart();
    let scene = Rc::clone(&ctx.scene.read());
    let hover = ctx.effective_hover_bucket();
    let selected_idx = *ctx.selected_bucket.read();
    let brush_preview = *ctx.brush_preview.read();
    let show_callouts = *ctx.show_callouts.read();

    let selected_bucket = selected_idx.and_then(|idx| scene.hit_buckets.get(idx));
    let active_bucket = hover.and_then(|h| scene.hit_buckets.get(h.bucket_idx));
    let peak_callout = (show_callouts
        && active_bucket.is_none()
        && selected_bucket.is_none()
        && brush_preview.is_none())
    .then(|| compute_peak_callout(&scene))
    .flatten();

    let n_buckets = scene.hit_buckets.len().max(1);
    let band_w = (scene.plot_box.w / (n_buckets as f64)).clamp(14.0, 52.0);
    let band_h = (scene.plot_box.h / (n_buckets as f64)).clamp(14.0, 34.0);
    let show_hover = active_bucket.filter(|b| selected_bucket.is_none_or(|s| s.index != b.index));

    rsx! {
        if let Some((bx0, bx1)) = brush_preview {
            {render_brush_window(&scene, bx0, bx1)}
        }
        if let Some(sel) = selected_bucket {
            {render_selection_layer(&scene, sel, band_w, band_h)}
        }
        if let Some(bucket) = show_hover {
            {render_hover_layer(&scene, bucket)}
        }
        if let Some(c) = peak_callout {
            {render_peak_callout(&c)}
        }
    }
}

fn render_brush_window(scene: &SceneIr, bx0: f64, bx1: f64) -> Element {
    let left = bx0.min(bx1);
    let width = (bx1 - bx0).abs().max(2.0);
    rsx! {
        g { "data-chart-brush": "",
            rect {
                x: "{left}",
                y: "{scene.plot_box.y}",
                width: "{width}",
                height: "{scene.plot_box.h}",
                fill: "var(--kit-accent, var(--dx-accent, #6366f1))",
                fill_opacity: "0.2",
                stroke: "var(--kit-accent, var(--dx-accent, #6366f1))",
                stroke_width: "1.4",
                stroke_dasharray: "4 2",
            }
        }
    }
}

fn render_selection_layer(scene: &SceneIr, sel: &HitBucket, band_w: f64, band_h: f64) -> Element {
    rsx! {
        g {
            "data-chart-selection": "",
            "data-selected-index": "{sel.index}",
            "data-selected-label": "{sel.label}",
            match scene.hit_mode {
                HitMode::CartesianX | HitMode::Cartesian2D => render_cartesian_x_sel(scene, sel, band_w),
                HitMode::CartesianY => render_cartesian_y_sel(scene, sel, band_h),
                HitMode::PolarSlice => render_polar_slice_sel(scene, sel),
                HitMode::PolarRing => render_polar_ring_sel(scene, sel),
                HitMode::PolarRadar => render_polar_radar_sel(scene, sel),
                _ => rsx! {},
            }
        }
    }
}

fn render_cartesian_x_sel(scene: &SceneIr, sel: &HitBucket, band_w: f64) -> Element {
    rsx! {
        if let Some(bx) = sel.x {
            rect {
                "data-part": "selection-band",
                x: "{(bx - band_w * 0.5).max(scene.plot_box.x)}",
                y: "{scene.plot_box.y}",
                width: "{band_w.min(scene.plot_box.w)}",
                height: "{scene.plot_box.h}",
                rx: "4",
                fill: "var(--kit-accent, var(--dx-accent, #6366f1))",
                fill_opacity: "0.14",
            }
            line {
                "data-part": "selection-line",
                x1: "{bx}",
                y1: "{scene.plot_box.y}",
                x2: "{bx}",
                y2: "{scene.plot_box.y + scene.plot_box.h}",
                stroke: "var(--kit-accent, var(--dx-accent, #6366f1))",
                stroke_opacity: "0.75",
                stroke_width: "1.6",
            }
        }
        for (ri, row) in sel.rows.iter().enumerate() {
            if let (Some(px), Some(py)) = (row.px, row.py) {
                g { key: "sel-{ri}",
                    circle { cx: "{px}", cy: "{py}", r: "9.0", fill: "{row.color}", fill_opacity: "0.24" }
                    circle {
                        "data-part": "selection-dot",
                        cx: "{px}",
                        cy: "{py}",
                        r: "5.6",
                        fill: "{row.color}",
                        stroke: "#ffffff",
                        stroke_width: "2.2",
                    }
                }
            }
        }
    }
}

fn render_cartesian_y_sel(scene: &SceneIr, sel: &HitBucket, band_h: f64) -> Element {
    rsx! {
        if let Some(by) = sel.y {
            rect {
                "data-part": "selection-band",
                x: "{scene.plot_box.x}",
                y: "{(by - band_h * 0.5).max(scene.plot_box.y)}",
                width: "{scene.plot_box.w}",
                height: "{band_h.min(scene.plot_box.h)}",
                rx: "4",
                fill: "var(--kit-accent, var(--dx-accent, #6366f1))",
                fill_opacity: "0.14",
            }
        }
        for (ri, row) in sel.rows.iter().enumerate() {
            if let (Some(px), Some(py)) = (row.px, row.py) {
                circle {
                    key: "sy-{ri}",
                    "data-part": "selection-dot",
                    cx: "{px}",
                    cy: "{py}",
                    r: "5.8",
                    fill: "{row.color}",
                    stroke: "#ffffff",
                    stroke_width: "2.2",
                }
            }
        }
    }
}

#[inline]
fn polar_ring_center(scene: &SceneIr) -> (f64, f64) {
    if scene.plot_box.w > 0.0 && scene.plot_box.h > 0.0 {
        (scene.plot_box.x + scene.plot_box.w * 0.5, scene.plot_box.y + scene.plot_box.h * 0.5)
    } else {
        (scene.width * 0.5, scene.height * 0.5)
    }
}

fn polar_arc_d(
    scene: &SceneIr,
    bucket: &HitBucket,
    is_ring: bool,
    pad_r: f64,
) -> Option<(String, String)> {
    let (in_r, out_r, s, e) = (bucket.in_r?, bucket.out_r?, bucket.start_deg?, bucket.end_deg?);
    let col = bucket.rows.first().map_or("#6366f1", |r| r.color.as_ref()).to_string();
    let (cx, cy, s_deg, e_deg) = if is_ring {
        let (cx, cy) = polar_ring_center(scene);
        (cx, cy, s, e)
    } else {
        (scene.width * 0.5, scene.height * 0.5, s + 90.0, e + 90.0)
    };
    Some((donut_arc_path(cx, cy, in_r, out_r + pad_r, s_deg, e_deg), col))
}

fn render_polar_slice_sel(scene: &SceneIr, sel: &HitBucket) -> Element {
    let Some((d, col)) = polar_arc_d(scene, sel, false, 3.0) else {
        return rsx! {};
    };
    rsx! {
        path { "data-part": "selection-slice", d: "{d}", fill: "{col}", fill_opacity: "1.0", stroke: "#ffffff", stroke_width: "2.4" }
    }
}

fn render_polar_ring_sel(scene: &SceneIr, sel: &HitBucket) -> Element {
    let Some((d, col)) = polar_arc_d(scene, sel, true, 1.5) else {
        return rsx! {};
    };
    rsx! {
        path { "data-part": "selection-ring", d: "{d}", fill: "{col}", fill_opacity: "1.0", stroke: "#ffffff", stroke_width: "2.0" }
    }
}

fn render_polar_radar_sel(scene: &SceneIr, sel: &HitBucket) -> Element {
    rsx! {
        if let (Some(ax), Some(ay)) = (sel.x, sel.y) {
            line {
                "data-part": "selection-line",
                x1: "{scene.width * 0.5}",
                y1: "{scene.height * 0.5}",
                x2: "{ax}",
                y2: "{ay}",
                stroke: "var(--kit-accent, var(--dx-accent, #6366f1))",
                stroke_width: "2.0",
            }
            circle {
                "data-part": "selection-dot",
                cx: "{ax}",
                cy: "{ay}",
                r: "6.0",
                fill: "var(--kit-accent, var(--dx-accent, #6366f1))",
                stroke: "#ffffff",
                stroke_width: "2.0",
            }
        }
    }
}

fn render_hover_layer(scene: &SceneIr, bucket: &HitBucket) -> Element {
    rsx! {
        g { "data-chart-overlay": "",
            match scene.hit_mode {
                HitMode::CartesianX | HitMode::Cartesian2D => rsx! {
                    if let Some(bx) = bucket.x {
                        line {
                            "data-part": "crosshair",
                            x1: "{bx}", y1: "{scene.plot_box.y}", x2: "{bx}", y2: "{scene.plot_box.y + scene.plot_box.h}",
                            stroke: "currentColor", stroke_opacity: "0.28", stroke_width: "1.2", stroke_dasharray: "3 3",
                        }
                    }
                    {render_hover_dots(bucket, 4.8, "hr")}
                },
                HitMode::CartesianY => rsx! {
                    if let Some(by) = bucket.y {
                        line {
                            "data-part": "crosshair",
                            x1: "{scene.plot_box.x}", y1: "{by}", x2: "{scene.plot_box.x + scene.plot_box.w}", y2: "{by}",
                            stroke: "currentColor", stroke_opacity: "0.28", stroke_width: "1.2", stroke_dasharray: "3 3",
                        }
                    }
                    {render_hover_dots(bucket, 4.8, "hy")}
                },
                HitMode::PolarSlice | HitMode::PolarRing | HitMode::PolarRadar => {
                    render_polar_hover(scene, bucket)
                }
                _ => rsx! {},
            }
        }
    }
}

fn render_polar_hover(scene: &SceneIr, bucket: &HitBucket) -> Element {
    match scene.hit_mode {
        HitMode::PolarSlice => {
            if let Some((d, col)) = polar_arc_d(scene, bucket, false, 2.5) {
                rsx! {
                    path {
                        "data-part": "hover-slice", d: "{d}", fill: "{col}", fill_opacity: "0.95",
                        stroke: "var(--kit-surface, var(--dx-chart-surface, #ffffff))", stroke_width: "2.0",
                    }
                }
            } else {
                render_hover_dots(bucket, 5.2, "hp")
            }
        }
        HitMode::PolarRing => rsx! {
            if let Some((d, col)) = polar_arc_d(scene, bucket, true, 1.5) {
                path {
                    "data-part": "hover-ring", d: "{d}", fill: "{col}", fill_opacity: "0.95",
                    stroke: "var(--kit-surface, var(--dx-chart-surface, #ffffff))", stroke_width: "1.6",
                }
            }
            {render_hover_dots(bucket, 5.2, "hp")}
        },
        _ => rsx! {
            if let (Some(ax), Some(ay)) = (bucket.x, bucket.y) {
                line {
                    "data-part": "crosshair",
                    x1: "{scene.width * 0.5}", y1: "{scene.height * 0.5}", x2: "{ax}", y2: "{ay}",
                    stroke: "currentColor", stroke_opacity: "0.32", stroke_width: "1.2", stroke_dasharray: "3 3",
                }
            }
            {render_hover_dots(bucket, 5.2, "hp")}
        },
    }
}

fn render_hover_dots(bucket: &HitBucket, radius: f64, prefix: &str) -> Element {
    rsx! {
        for (ri, row) in bucket.rows.iter().enumerate() {
            if let (Some(px), Some(py)) = (row.px, row.py) {
                circle {
                    key: "{prefix}-{ri}", "data-part": "hover-dot", cx: "{px}", cy: "{py}", r: "{radius}",
                    fill: "{row.color}", stroke: "var(--kit-surface, var(--dx-chart-surface, #ffffff))", stroke_width: "2",
                }
            }
        }
    }
}

fn render_peak_callout(c: &PeakCallout) -> Element {
    rsx! {
        g { "data-chart-callout": "",
            circle { cx: "{c.ax}", cy: "{c.ay}", r: "3.4", fill: "{c.color}" }
            if let (Some(kx), Some(ky)) = (c.kx, c.ky) {
                polyline {
                    points: "{c.ax},{c.ay} {kx},{ky} {c.ex},{c.ey}",
                    fill: "none", stroke: "{c.color}", stroke_width: "1.3", stroke_dasharray: "2.5 2",
                }
            } else {
                line {
                    x1: "{c.ax}", y1: "{c.ay}", x2: "{c.ex}", y2: "{c.ey}",
                    stroke: "{c.color}", stroke_width: "1.3", stroke_dasharray: "2.5 2",
                }
            }
            rect {
                x: "{c.tx}", y: "{c.ty}", width: "{c.box_w}", height: "22", rx: "7",
                fill: "var(--kit-surface-elevated, var(--dx-chart-callout-bg, var(--dx-chart-surface, #ffffff)))",
                stroke: "{c.color}", stroke_width: "1.1",
            }
            text {
                x: "{c.tx + c.box_w * 0.5}", y: "{c.ty + 14.5}", text_anchor: "middle",
                fill: "var(--kit-text, var(--dx-chart-callout-fg, var(--chart-text, #09090b)))",
                font_size: "10", font_weight: "600",
                "{c.text}"
            }
        }
    }
}
