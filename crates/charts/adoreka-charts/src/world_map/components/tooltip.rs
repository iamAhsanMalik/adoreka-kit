//! Headless composable `world_map::Tooltip` component.

use adoreka_charts_core::TooltipMode;
use dioxus::prelude::*;

use super::super::context::use_world_map;

/// Accessible tooltip displaying the hovered or focused country, marker, or route.
/// Uses `role="status"` + `aria-live="polite"` on keyboard focus (cursor = `None`) and
/// `role="tooltip"` during continuous pointer hover to avoid flooding screen readers.
#[component]
pub fn Tooltip(
    #[props(default)] mode: TooltipMode,
    #[props(default)] class: String,
    /// Optional custom tooltip content overriding the default pill.
    #[props(default)]
    children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_world_map();
    if mode == TooltipMode::Off {
        return rsx! {};
    }
    if let Some(custom) = children {
        return rsx! {
            div {
                class: "{class}",
                "data-world-map-tooltip": "",
                "data-mode": mode.as_str(),
                ..attributes,
                {custom}
            }
        };
    }
    let enabled = *ctx.show_country_on_hover.read();
    let hovered = if enabled { ctx.hovered_region.read().clone() } else { None };
    let cursor = if mode == TooltipMode::Cursor {
        *ctx.hover_client.read()
    } else {
        *ctx.hover_client.peek()
    };
    let is_active = hovered.is_some();
    let announce_live = is_active && cursor.is_none();
    let sr_announcement =
        if announce_live { hovered.clone().unwrap_or_default() } else { String::new() };
    let role_attr = is_active.then_some("tooltip");

    let style = if !is_active {
        "display:none;pointer-events:none;".to_string()
    } else if mode == TooltipMode::Cursor
        && let Some((cx, cy)) = cursor
    {
        format!(
            "display:block;position:fixed;left:0;top:0;right:auto;transform:translate3d(clamp(10px, {:.1}px, calc(100vw - 240px)), clamp(12px, {:.1}px, calc(100vh - 64px)), 0);will-change:transform;pointer-events:none;z-index:40;",
            cx + 14.0,
            cy - 34.0
        )
    } else {
        "display:block;position:absolute;left:auto;right:12px;top:48px;pointer-events:none;z-index:40;"
            .to_string()
    };

    rsx! {
        div {
            role: "status",
            "aria-live": "polite",
            "aria-atomic": "true",
            "data-world-map-sr-live": "",
            style: crate::SR_ONLY_STYLE,
            "{sr_announcement}"
        }
        div {
            role: role_attr,
            "aria-hidden": if is_active { None } else { Some("true") },
            class: "{class}",
            "data-world-map-tooltip": "",
            "data-mode": mode.as_str(),
            "data-active": if is_active { "true" } else { "false" },
            style: "{style}",
            ..attributes,
            if let Some(ref region) = hovered {
                "{region}"
            }
        }
    }
}
