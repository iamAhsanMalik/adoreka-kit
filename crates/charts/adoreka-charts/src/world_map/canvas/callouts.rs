//! Pinned country callout SVG layer for `world_map::Canvas`.

use adoreka_charts_core::world_map::{PlacedCallout, iso2_to_flag};
use dioxus::prelude::*;

use super::super::context::{HoveredMapTarget, WorldMapContext};
use super::super::style::{CALLOUT_BG_VAR, CALLOUT_FG_VAR};

pub(super) fn render_callouts(
    callouts: &[PlacedCallout],
    mut ctx: WorldMapContext,
    mut active_overlay_key: Signal<Option<String>>,
) -> Element {
    rsx! {
        g { "data-world-map-callouts": "", style: "pointer-events:none;",
            for item in callouts.iter() {
                {
                    let flag = iso2_to_flag(&item.code);
                    let c_name = item.name.clone();
                    let c_name_click = item.name.clone();
                    let c_code = item.code.clone();
                    let c_ov_enter = format!("pc-{}", item.code);
                    let c_ov_leave = c_ov_enter.clone();
                    let c_metric = item.primary_metric.clone();
                    let hover_text = format!(
                        "{flag} {} ({}) — {}",
                        item.name, item.code, item.primary_metric
                    );
                    rsx! {
                        g {
                            key: "pc-{item.code}",
                            "data-world-map-callout": "{item.code}",
                            style: "pointer-events:auto;cursor:pointer;",
                            onpointerdown: move |evt| {
                                evt.stop_propagation();
                            },
                            onclick: move |evt| {
                                evt.stop_propagation();
                                ctx.selected_marker.set(None);
                                ctx.select_country(c_name_click.clone());
                            },
                            onpointerenter: move |evt| {
                                active_overlay_key.set(Some(c_ov_enter.clone()));
                                if *ctx.show_country_on_hover.peek() {
                                    let pt = evt.client_coordinates();
                                    ctx.set_hovered(
                                        Some(HoveredMapTarget::Callout {
                                            name: c_name.clone(),
                                            code: c_code.clone(),
                                            primary_metric: c_metric.clone(),
                                        }),
                                        Some(hover_text.clone()),
                                        Some((pt.x, pt.y)),
                                    );
                                }
                            },
                            onpointerleave: move |_| {
                                if active_overlay_key.peek().as_deref()
                                    == Some(c_ov_leave.as_str())
                                {
                                    active_overlay_key.set(None);
                                    ctx.clear_hover();
                                }
                            },
                            line {
                                x1: "{item.px}",
                                y1: "{item.py}",
                                x2: "{item.bx}",
                                y2: "{item.by}",
                                stroke: "{item.color}",
                                stroke_width: "1.3",
                                stroke_dasharray: "3 2",
                                style: "pointer-events:none;",
                            }
                            circle {
                                cx: "{item.px}",
                                cy: "{item.py}",
                                r: "4.2",
                                fill: "{item.color}",
                                stroke: "{CALLOUT_BG_VAR}",
                                stroke_width: "1.4",
                            }
                            rect {
                                x: "{item.tx}",
                                y: "{item.ty}",
                                width: "{item.box_w}",
                                height: "{item.box_h}",
                                rx: "7",
                                fill: "{CALLOUT_BG_VAR}",
                                stroke: "{item.color}",
                                stroke_width: "1.1",
                            }
                            text {
                                x: "{item.tx + 8.0}",
                                y: "{item.ty + 12.5}",
                                fill: "{CALLOUT_FG_VAR}",
                                font_size: "10",
                                font_weight: "600",
                                "{flag} {item.name} ({item.code})"
                            }
                            text {
                                x: "{item.tx + 8.0}",
                                y: "{item.ty + 24.5}",
                                fill: "{CALLOUT_FG_VAR}",
                                fill_opacity: "0.92",
                                font_size: "9.5",
                                font_weight: "600",
                                "{item.primary_metric}"
                            }
                            if let Some(sec) = &item.secondary_metric {
                                text {
                                    x: "{item.tx + 8.0}",
                                    y: "{item.ty + 36.0}",
                                    fill: "{CALLOUT_FG_VAR}",
                                    fill_opacity: "0.72",
                                    font_size: "8.8",
                                    font_weight: "500",
                                    "{sec}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
