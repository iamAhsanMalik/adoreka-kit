//! Interactive chart surface (`chart::Canvas`) supporting SVG and optional `wasm32` `Canvas2D`,
//! pointer/keyboard hit-testing, brush zoom, and an isolated accessibility table.

#[cfg(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map")))]
mod a11y_throttle;
mod events;
#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
mod render_effect;

use std::rc::Rc;

use adoreka_charts_core::HitMode;
use dioxus::prelude::*;

use crate::chart::a11y_table::ChartA11yTable;
use crate::chart::context::use_chart;
use crate::chart::overlay::ChartHoverOverlay;
use crate::chart::svg_layer::{SceneProp, SvgSceneLayer};

/// Headless chart surface supporting both pure SVG and `HiDPI` HTML5 `Canvas2D` (`wasm32`).
#[component]
pub fn Canvas(
    #[props(default)] class: String,
    #[props(default)] aria_label: Option<String>,
    /// Optional custom SVG annotation elements rendered on top of the chart inside the `<svg>`.
    #[props(default)]
    children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_chart();
    let scene = Rc::clone(&ctx.scene.read());
    #[cfg(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map")))]
    let a11y_scene = a11y_throttle::use_throttled_a11y_scene(ctx.scene, &scene);
    #[cfg(not(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map"))))]
    let a11y_scene = Rc::clone(&scene);

    let is_canvas = ctx.active_renderer() == "canvas";
    let has_selection = ctx.has_valid_selection();
    let is_brushable = *ctx.brush_enabled.read()
        && matches!(scene.hit_mode, HitMode::CartesianX | HitMode::Cartesian2D);
    let sid = ctx.surface_id.read().clone();
    let surface_rect = use_signal(|| None::<(f64, f64, f64, f64)>);
    let mut mounted_surface = use_signal(|| None::<Rc<MountedData>>);
    let brush_anchor = use_signal(|| None::<(f64, usize)>);
    let pan_anchor = use_signal(|| None::<(f64, usize, usize)>);
    let did_brush_drag = use_signal(|| false);

    #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
    let canvas_handles = render_effect::use_canvas_render_effect(ctx);

    let input =
        events::CanvasInputState { ctx, surface_rect, brush_anchor, pan_anchor, did_brush_drag };
    let on_pointer_leave =
        move |_| clear_pointer_state(ctx, brush_anchor, pan_anchor, did_brush_drag);
    let on_double_click = move |_| {
        if *ctx.brush_enabled.peek() {
            let mut c = ctx;
            c.reset_zoom();
        }
    };
    let on_pointer_enter = move |_| async move {
        if let Some(data) = mounted_surface.peek().clone() {
            events::refresh_surface_rect(&data, surface_rect).await;
        }
    };
    let view_box = format!("0 0 {} {}", scene.width, scene.height);
    let resolved_label = aria_label.unwrap_or_else(|| {
        format!(
            "Interactive {} chart. Click or use arrow keys and Enter to inspect and highlight data points.",
            ctx.kind.read().as_str()
        )
    });
    let table_id = ctx.a11y_table_element_id();
    let cursor_css = if is_brushable { "crosshair" } else { "pointer" };
    let touch_css = if is_brushable { "touch-action:none;" } else { "" };
    let described_by = (!scene.hit_buckets.is_empty()).then_some(table_id.as_str());
    let labelled_by = (*ctx.has_title.read()).then_some(ctx.title_element_id());

    rsx! {
        div {
            "data-chart-canvas-wrap": "",
            "data-has-selection": if has_selection { "true" } else { "false" },
            style: "position:relative;",
            class: "{class}",
            ..attributes,
            if is_canvas {
                canvas {
                    id: "{ctx.canvas_element_id()}", "data-chart-canvas": "", "data-renderer": "canvas",
                    tabindex: "0", role: "group", "aria-roledescription": "interactive chart",
                    "aria-label": "{resolved_label}", "aria-labelledby": labelled_by, "aria-describedby": described_by,
                    style: format!("display:block;width:100%;height:auto;aspect-ratio:{} / {};cursor:{cursor_css};user-select:none;{touch_css}", scene.width, scene.height),
                    onmounted: move |evt| {
                        #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
                        let mount_handles = canvas_handles.clone();
                        #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
                        let mount_cid = ctx.canvas_element_id();
                        async move {
                            let data = evt.data();
                            mounted_surface.set(Some(data.clone()));
                            events::refresh_surface_rect(&data, surface_rect).await;
                            #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
                            mount_handles.draw_initial(&mount_cid, ctx);
                        }
                    },
                    onpointerenter: on_pointer_enter, onpointermove: move |e| events::handle_pointer_move(&e, input),
                    onpointerdown: move |e| events::handle_pointer_down(&e, input), onpointerup: move |e| events::handle_pointer_up(&e, input),
                    onpointercancel: on_pointer_leave, onclick: move |e| events::handle_click(&e, input),
                    ondoubleclick: on_double_click, onpointerleave: on_pointer_leave,
                    onwheel: move |e| events::handle_wheel(&e, input), onkeydown: move |e| events::handle_keydown(&e, input),
                }
                svg {
                    "data-chart-overlay-svg": "", "aria-hidden": "true",
                    view_box: "{view_box}", width: "{scene.width}", height: "{scene.height}",
                    style: "position:absolute;inset:0;width:100%;height:100%;pointer-events:none;",
                    ChartHoverOverlay {}
                    if let Some(annotations) = children { {annotations} }
                }
            } else {
                svg {
                    "data-chart-canvas": "", "data-renderer": "svg", tabindex: "0", role: "group",
                    "aria-roledescription": "interactive chart",
                    "aria-label": "{resolved_label}", "aria-labelledby": labelled_by, "aria-describedby": described_by,
                    view_box: "{view_box}", width: "{scene.width}", height: "{scene.height}",
                    style: format!("display:block;width:100%;height:auto;cursor:{cursor_css};user-select:none;{touch_css}"),
                    onmounted: move |evt| async move {
                        let data = evt.data();
                        mounted_surface.set(Some(data.clone()));
                        events::refresh_surface_rect(&data, surface_rect).await;
                    },
                    onpointerenter: on_pointer_enter, onpointermove: move |e| events::handle_pointer_move(&e, input),
                    onpointerdown: move |e| events::handle_pointer_down(&e, input), onpointerup: move |e| events::handle_pointer_up(&e, input),
                    onpointercancel: on_pointer_leave, onclick: move |e| events::handle_click(&e, input),
                    ondoubleclick: on_double_click, onpointerleave: on_pointer_leave,
                    onwheel: move |e| events::handle_wheel(&e, input), onkeydown: move |e| events::handle_keydown(&e, input),
                    SvgSceneLayer { scene: SceneProp(Rc::clone(&scene)), sid, has_selection }
                    ChartHoverOverlay {}
                    if let Some(annotations) = children { {annotations} }
                }
            }
            ChartA11yTable { scene: SceneProp(a11y_scene), table_id, caption: resolved_label }
        }
    }
}

fn clear_pointer_state(
    mut ctx: crate::chart::context::ChartContext,
    mut brush_anchor: Signal<Option<(f64, usize)>>,
    mut pan_anchor: Signal<Option<(f64, usize, usize)>>,
    mut did_brush_drag: Signal<bool>,
) {
    brush_anchor.set(None);
    pan_anchor.set(None);
    did_brush_drag.set(false);
    if ctx.brush_preview.peek().is_some() {
        ctx.brush_preview.set(None);
    }
    if ctx.hover_bucket.peek().is_some() {
        ctx.set_hover(None);
    }
}
