//! Headless composable `world_map::Controls` toolbar component.

use adoreka_charts_core::world_map::MapProjection;
use dioxus::prelude::*;

use super::super::context::use_world_map;

/// Headless composable map controls toolbar (`projection`, `theme`, `zoom`, `auto-rotate`, `reset`).
#[component]
pub fn Controls(
    #[props(default = true)] show_projection: bool,
    #[props(default = true)] show_theme: bool,
    #[props(default = true)] show_zoom: bool,
    #[props(default = true)] show_rotate: bool,
    #[props(default = true)] show_reset: bool,
    #[props(default)] class: String,
    /// Optional custom controls overriding the default toolbar buttons.
    #[props(default)]
    children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_world_map();
    if let Some(custom) = children {
        return rsx! {
            div {
                "data-world-map-controls": "",
                role: "toolbar",
                "aria-label": "World map controls",
                class: "{class}",
                ..attributes,
                {custom}
            }
        };
    }
    let is_flat = *ctx.projection.read() == MapProjection::Flat;
    let active_theme = *ctx.theme.read();
    let is_rot = *ctx.auto_rotate.read();

    rsx! {
        div {
            "data-world-map-controls": "",
            role: "toolbar",
            "aria-label": "World map controls",
            class: "{class}",
            ..attributes,
            if show_projection {
                button {
                    r#type: "button",
                    "data-map-control": "projection",
                    "aria-pressed": if is_flat { "false" } else { "true" },
                    onclick: move |_| {
                        let next = if *ctx.projection.peek() == MapProjection::Globe {
                            MapProjection::Flat
                        } else {
                            MapProjection::Globe
                        };
                        ctx.set_projection(next);
                    },
                    "3D Globe"
                }
            }
            if show_theme {
                button {
                    r#type: "button",
                    "data-map-control": "theme",
                    onclick: move |_| ctx.cycle_theme(),
                    "Theme: {active_theme.label()}"
                }
            }
            if show_rotate {
                button {
                    r#type: "button",
                    "data-map-control": "auto-rotate",
                    "aria-pressed": if is_rot { "true" } else { "false" },
                    onclick: move |_| {
                        let next = !*ctx.auto_rotate.peek();
                        if next && *ctx.projection.peek() == MapProjection::Flat {
                            ctx.set_projection(MapProjection::Globe);
                        }
                        ctx.auto_rotate.set(next);
                    },
                    "Auto-rotate"
                }
            }
            if show_zoom {
                button {
                    r#type: "button",
                    "data-map-control": "zoom-in",
                    "aria-label": "Zoom in",
                    onclick: move |_| ctx.zoom_by(1.22),
                    "+"
                }
                button {
                    r#type: "button",
                    "data-map-control": "zoom-out",
                    "aria-label": "Zoom out",
                    onclick: move |_| ctx.zoom_by(0.82),
                    "−"
                }
            }
            if show_reset {
                button {
                    r#type: "button",
                    "data-map-control": "reset",
                    onclick: move |_| {
                        ctx.auto_rotate.set(false);
                        ctx.reset_view();
                    },
                    "Reset"
                }
            }
        }
    }
}
