//! Interactive 177-country Natural Earth globe/flat map surface (`world_map::Canvas`) using
//! delegated SVG hit-testing, keyboard navigation, and an isolated accessibility summary table.

mod callouts;
#[cfg(target_arch = "wasm32")]
mod canvas2d;
mod hit_test;
mod keyboard;
mod layers;
mod pointer;

use std::rc::Rc;

use adoreka_charts_core::world_map::MapProjection;
use dioxus::prelude::*;

use super::a11y::{WorldMapA11yTable, scene_has_a11y_table};
use super::context::use_world_map;
use super::overlay::WorldMapSelectionOverlay;

use callouts::render_callouts;
use keyboard::handle_map_keydown;
use layers::{render_countries, render_country_labels, render_markers, render_routes};
use pointer::MapPointerState;

pub(super) async fn refresh_svg_rect(
    data: &Rc<MountedData>,
    mut svg_rect: Signal<Option<(f64, f64, f64, f64)>>,
) {
    if let Ok(rect) = data.get_client_rect().await {
        let next = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
        let changed = (*svg_rect.peek()).is_none_or(|p| {
            (p.0 - next.0).abs() > 0.5
                || (p.1 - next.1).abs() > 0.5
                || (p.2 - next.2).abs() > 0.5
                || (p.3 - next.3).abs() > 0.5
        });
        if changed {
            svg_rect.set(Some(next));
        }
    }
}

/// Renders the memoized 177-country Natural Earth globe/flat map surface.
#[component]
pub fn Canvas(
    #[props(default)] class: String,
    #[props(default = true)] show_selection_callout: bool,
    /// Optional custom SVG annotation elements rendered on top of the map inside the `<svg>`.
    #[props(default)]
    children: Option<Element>,
) -> Element {
    let mut ctx = use_world_map();
    let scene = Rc::clone(&ctx.scene.read());
    let active_theme = *ctx.theme.read();
    let is_canvas = ctx.active_renderer() == "canvas";
    let cid = ctx.canvas_element_id();
    #[cfg(target_arch = "wasm32")]
    canvas2d::use_world_map_canvas_effect(ctx, is_canvas);
    let sid = ctx.surface_id.read().clone();
    let w = scene.width;
    let h = scene.height;
    let view_box = format!("0 0 {w} {h}");
    let ocean_grad_id = format!("dx-map-{sid}-ocean");
    let atmo_grad_id = format!("dx-map-{sid}-atmo");
    let ocean_grad_url = format!("url(#{ocean_grad_id})");
    let atmo_grad_url = format!("url(#{atmo_grad_id})");
    let a11y_table_id = format!("dx-map-{sid}-a11y");
    let has_a11y_table = scene_has_a11y_table(&scene);
    let described_by = has_a11y_table.then(|| a11y_table_id.clone());

    let needs_anim_css =
        scene.routes.iter().any(|r| r.animated) || scene.markers.iter().any(|m| m.pulse);
    let anim_css = if needs_anim_css {
        format!(
            "@keyframes dx-map-dash-{sid}{{from{{stroke-dashoffset:26;}}to{{stroke-dashoffset:0;}}}}\
             @keyframes dx-map-pulse-{sid}{{0%{{opacity:0.75;transform:scale(1);}}100%{{opacity:0;transform:scale(2.35);}}}}\
             @media (prefers-reduced-motion:reduce){{[data-world-map-canvas] [data-animated=\"true\"],[data-world-map-canvas] [data-part=\"marker-pulse\"]{{animation:none!important;}}}}",
        )
    } else {
        String::new()
    };

    let mut drag_anchor = use_signal(|| None::<(f64, f64, f64, f64)>);
    let last_drag_px = use_signal(|| (0.0_f64, 0.0_f64));
    let did_drag = use_signal(|| false);
    let active_pin_idx = use_signal(|| None::<usize>);
    let mut active_overlay_key = use_signal(|| None::<String>);
    let svg_rect = use_signal(|| None::<(f64, f64, f64, f64)>);
    let wheel_rect_in_flight = use_hook(|| Rc::new(std::cell::Cell::new(false)));
    let mut mounted_svg = use_signal(|| None::<Rc<MountedData>>);

    let ptr = MapPointerState {
        ctx,
        drag_anchor,
        last_drag_px,
        did_drag,
        active_overlay_key,
        svg_rect,
        mounted_svg,
    };

    let (ocean_inner, ocean_outer) = active_theme.ocean_colors();
    let base_stroke = active_theme.land_stroke();

    let countries_layer = render_countries(&scene.countries, active_theme, base_stroke);
    let routes_layer = render_routes(&scene.routes, &sid, ctx, active_overlay_key);
    let markers_layer = render_markers(&scene.markers, &sid);
    let labels_layer = render_country_labels(&scene.country_labels);
    let callouts_layer = render_callouts(&scene.callouts, ctx, active_overlay_key);

    let on_mounted = move |evt: MountedEvent| async move {
        let data = evt.data();
        mounted_svg.set(Some(data.clone()));
        refresh_svg_rect(&data, svg_rect).await;
    };
    let on_enter = move |_| async move {
        if let Some(data) = mounted_svg.peek().clone() {
            refresh_svg_rect(&data, svg_rect).await;
        }
    };
    let on_up = move |_| {
        drag_anchor.set(None);
        ctx.is_dragging.set(false);
    };
    let on_leave = move |_| {
        drag_anchor.set(None);
        active_overlay_key.set(None);
        ctx.is_dragging.set(false);
        ctx.clear_hover();
    };
    let on_click = move |evt: MouseEvent| {
        let client = evt.client_coordinates();
        let coords = evt.element_coordinates();
        let click_sc = Rc::clone(&ctx.scene.peek());
        let click_cam = *ctx.camera.peek();
        async move {
            pointer::handle_click_async(client, coords, click_sc, click_cam, &ptr).await;
        }
    };
    let canvas_label = "Interactive 177-country geospatial world map. Drag or press Shift+arrow keys to rotate, use + and - keys (or Ctrl+scroll) to zoom, click or use arrow keys and Enter to inspect countries.";
    let canvas_style = format!("display:block;width:100%;height:auto;aspect-ratio:{w} / {h};");

    rsx! {
        div {
            "data-world-map-canvas-wrap": "",
            style: "position:relative;",
            class: "{class}",
            if is_canvas {
                canvas {
                    id: "{cid}",
                    "data-world-map-canvas": "",
                    "data-renderer": "canvas",
                    tabindex: "0",
                    role: "group",
                    "aria-roledescription": "interactive world map",
                    "aria-label": "{canvas_label}",
                    "aria-describedby": described_by.clone(),
                    style: "{canvas_style}",
                    onmounted: on_mounted,
                    onpointerenter: on_enter,
                    onkeydown: move |evt| handle_map_keydown(&evt, ctx, active_pin_idx),
                    onwheel: move |evt| pointer::handle_wheel(&evt, ptr, &wheel_rect_in_flight),
                    oncontextmenu: move |evt| pointer::handle_context_menu(&evt, &ptr),
                    onpointerdown: move |evt| pointer::handle_pointer_down(&evt, ptr),
                    onpointermove: move |evt| pointer::handle_pointer_move(&evt, ptr),
                    onpointerup: on_up,
                    onpointercancel: on_up,
                    onpointerleave: on_leave,
                    onclick: on_click,
                }
                svg {
                    "data-world-map-overlay-svg": "",
                    "aria-hidden": "true",
                    view_box: "{view_box}",
                    width: "{w}",
                    height: "{h}",
                    style: "position:absolute;inset:0;width:100%;height:100%;pointer-events:none;",
                    WorldMapSelectionOverlay { show_callout: show_selection_callout }
                    {callouts_layer}
                    if let Some(annotations) = children {
                        {annotations}
                    }
                }
            } else {
                svg {
                    "data-world-map-canvas": "",
                    "data-renderer": "svg",
                    tabindex: "0",
                    role: "group",
                    "aria-roledescription": "interactive world map",
                    "aria-label": "{canvas_label}",
                    "aria-describedby": described_by,
                    view_box: "{view_box}",
                    width: "{w}",
                    height: "{h}",
                    style: "display:block;width:100%;height:auto;",
                    onmounted: on_mounted,
                    onpointerenter: on_enter,
                    onkeydown: move |evt| handle_map_keydown(&evt, ctx, active_pin_idx),
                    onwheel: move |evt| pointer::handle_wheel(&evt, ptr, &wheel_rect_in_flight),
                    oncontextmenu: move |evt| pointer::handle_context_menu(&evt, &ptr),
                    onpointerdown: move |evt| pointer::handle_pointer_down(&evt, ptr),
                    onpointermove: move |evt| pointer::handle_pointer_move(&evt, ptr),
                    onpointerup: on_up,
                    onpointercancel: on_up,
                    onpointerleave: on_leave,
                    onclick: on_click,

                    defs {
                        radialGradient {
                            id: "{ocean_grad_id}",
                            cx: "40%",
                            cy: "36%",
                            r: "68%",
                            stop { offset: "0%", stop_color: "{ocean_inner}" }
                            stop { offset: "100%", stop_color: "{ocean_outer}" }
                        }
                        radialGradient {
                            id: "{atmo_grad_id}",
                            cx: "50%",
                            cy: "50%",
                            r: "50%",
                            stop { offset: "86%", stop_color: "#38bdf8", stop_opacity: "0" }
                            stop { offset: "100%", stop_color: "#60a5fa", stop_opacity: "0.26" }
                        }
                        if needs_anim_css {
                            style { "{anim_css}" }
                        }
                    }

                    if scene.projection == MapProjection::Globe {
                        circle {
                            cx: "{w * 0.5}",
                            cy: "{h * 0.5}",
                            r: "{scene.globe_radius + 4.0}",
                            fill: "{atmo_grad_url}",
                            "aria-hidden": "true",
                        }
                        circle {
                            cx: "{w * 0.5}",
                            cy: "{h * 0.5}",
                            r: "{scene.globe_radius}",
                            fill: "{ocean_grad_url}",
                            stroke: "rgba(96, 165, 250, 0.35)",
                            stroke_width: "1.4",
                        }
                    } else {
                        rect {
                            x: "0",
                            y: "0",
                            width: "{w}",
                            height: "{h}",
                            rx: "10",
                            fill: "{ocean_grad_url}",
                            stroke: "var(--dx-map-border, #3f3f46)",
                            stroke_width: "1",
                        }
                    }

                    g { "data-world-map-graticule": "", "aria-hidden": "true",
                        for (gi, d) in scene.graticule.iter().enumerate() {
                            path {
                                key: "grat-{gi}",
                                d: "{d}",
                                fill: "none",
                                stroke: "var(--dx-map-border, #3f3f46)",
                                stroke_width: "0.55",
                                stroke_opacity: "0.24",
                            }
                        }
                    }

                    {countries_layer}
                    WorldMapSelectionOverlay { show_callout: show_selection_callout }
                    {routes_layer}
                    {markers_layer}
                    {labels_layer}
                    {callouts_layer}

                    if let Some(annotations) = children {
                        {annotations}
                    }
                }
            }

            WorldMapA11yTable { scene, table_id: a11y_table_id }
        }
    }
}
