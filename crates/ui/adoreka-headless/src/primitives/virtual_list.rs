//! Fixed-row-height virtualized list window math and scrollable container primitive.

use dioxus::prelude::*;

use crate::core::{dom, use_unique_id};

/// Computes `(start, end, top_spacer_px, bottom_spacer_px)` for a fixed-height virtual list.
pub fn virtual_range(
    total: usize,
    item_height: f64,
    viewport_height: f64,
    scroll_top: f64,
    overscan: usize,
) -> (usize, usize, f64, f64) {
    if total == 0 || !item_height.is_finite() || item_height <= 0.0 {
        return (0, 0, 0.0, 0.0);
    }
    let vp = if viewport_height.is_finite() { viewport_height.max(0.0) } else { 0.0 };
    let max_scroll = (total as f64 * item_height - vp).max(0.0);
    let scroll = if scroll_top.is_finite() { scroll_top.clamp(0.0, max_scroll) } else { 0.0 };
    let first_visible = (scroll / item_height).floor() as usize;
    let visible_count = (vp / item_height).ceil() as usize;
    let start = first_visible.saturating_sub(overscan).min(total);
    let end = first_visible.saturating_add(visible_count).saturating_add(overscan).min(total);
    let top_px = start as f64 * item_height;
    let bottom_px = total.saturating_sub(end) as f64 * item_height;
    (start, end, top_px, bottom_px)
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of logical rows.
    pub total_items: usize,
    /// Fixed height of each row in pixels.
    #[props(default = 40.0)]
    pub item_height: f64,
    /// Viewport height in pixels.
    #[props(default = 320.0)]
    pub viewport_height: f64,
    /// Extra rows rendered above and below the visible window.
    #[props(default = 3)]
    pub overscan: usize,
    /// Optional accessible label for the virtualized list.
    #[props(default)]
    pub aria_label: Option<String>,
    /// Render callback receiving `(row_index)`.
    pub render_item: Callback<usize, Element>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Scrollable virtual list container rendering only the visible window plus overscan spacers.
#[component]
pub fn Root(props: RootProps) -> Element {
    let list_id = use_unique_id();
    let mut scroll_top = use_signal(|| 0.0f64);
    let (start, end, top_px, bottom_px) = virtual_range(
        props.total_items,
        props.item_height,
        props.viewport_height,
        *scroll_top.read(),
        props.overscan,
    );
    let lid = list_id.read().clone();

    rsx! {
        div {
            id: "{lid}",
            role: "list",
            aria_label: props.aria_label,
            tabindex: "0",
            "data-slot": "virtual-list",
            style: "overflow-y: auto; height: {props.viewport_height}px;",
            onscroll: move |_| {
                if let Some(top) = dom::get_scroll_top(&list_id.peek()) {
                    scroll_top.set(top);
                }
            },
            ..props.attributes,
            div { aria_hidden: "true", style: "height: {top_px}px;" }
            for idx in start..end {
                div {
                    key: "{idx}",
                    role: "listitem",
                    aria_setsize: "{props.total_items}",
                    aria_posinset: "{idx + 1}",
                    "data-virtual-index": "{idx}",
                    "data-slot": "virtual-list-item",
                    style: "height: {props.item_height}px;",
                    {props.render_item.call(idx)}
                }
            }
            div { aria_hidden: "true", style: "height: {bottom_px}px;" }
        }
    }
}
