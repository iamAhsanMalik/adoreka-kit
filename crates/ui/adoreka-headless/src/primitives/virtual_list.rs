//! Fixed-row-height virtualized list window math and scrollable container primitive.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{dom, merge_attributes, use_unique_id};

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
    let visible_count = ((vp + (scroll % item_height)) / item_height).ceil() as usize;
    let start = first_visible.saturating_sub(overscan).min(total);
    let end = first_visible.saturating_add(visible_count).saturating_add(overscan).min(total);
    let top_px = start as f64 * item_height;
    let bottom_px = total.saturating_sub(end) as f64 * item_height;
    (start, end, top_px, bottom_px)
}

/// Returns `true` when the rendered `(start, end)` row slice changed across a scroll update.
#[must_use]
pub const fn window_range_changed(
    prev: (usize, usize, f64, f64),
    next: (usize, usize, f64, f64),
) -> bool {
    prev.0 != next.0 || prev.1 != next.1
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Total number of logical rows.
    pub total_items: usize,
    /// Fixed height of each row in pixels.
    #[props(default = 40.0)]
    pub item_height: f64,
    /// Viewport height in pixels (used as initial and fallback container height).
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
    use_sync_explicit_id(list_id, &props.attributes);
    let mut scroll_top = use_hook(|| CopyValue::new(0.0f64));
    let mut measured_height = use_signal(|| None::<f64>);
    let mut mounted_el = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let total_items = props.total_items;
    let item_height = props.item_height;
    let viewport_height = props.viewport_height;
    let overscan = props.overscan;

    let mut rendered_window =
        use_signal(|| virtual_range(total_items, item_height, viewport_height, 0.0, overscan));

    use_effect(use_reactive!(|(total_items, item_height, viewport_height, overscan)| {
        let vp = measured_height.read().unwrap_or(viewport_height);
        let top = *scroll_top.peek();
        let next = virtual_range(total_items, item_height, vp, top, overscan);
        if *rendered_window.peek() != next {
            rendered_window.set(next);
        }
    }));

    let measure_height = move |node: Option<Rc<MountedData>>| {
        if let Some(el) = node {
            spawn(async move {
                if let Ok(rect) = el.get_client_rect().await {
                    let h = rect.height();
                    if h.is_finite() && h > 0.0 && *measured_height.peek() != Some(h) {
                        measured_height.set(Some(h));
                    }
                }
            });
        }
    };

    let (start, end, top_px, bottom_px) = *rendered_window.read();
    let lid = list_id.read().clone();
    let base_attrs = vec![
        Attribute::new("id", lid, None, false),
        Attribute::new(
            "style",
            format!("overflow-y: auto; height: {}px;", props.viewport_height),
            None,
            false,
        ),
    ];
    let merged_attrs = merge_attributes(vec![base_attrs, props.attributes]);

    rsx! {
        div {
            role: "list",
            aria_label: props.aria_label,
            tabindex: "0",
            "data-slot": "virtual-list",
            onmounted: move |evt| {
                let data = evt.data();
                mounted_el.set(Some(data.clone()));
                measure_height(Some(data));
            },
            onresize: move |_| {
                let data = mounted_el.peek().clone();
                measure_height(data);
            },
            onscroll: move |_| {
                if let Some(top) = dom::get_scroll_top(&list_id.peek()) {
                    scroll_top.set(top);
                    let vp = measured_height.peek().unwrap_or(viewport_height);
                    let next = virtual_range(total_items, item_height, vp, top, overscan);
                    let prev = *rendered_window.peek();
                    if window_range_changed(prev, next) {
                        rendered_window.set(next);
                    }
                }
            },
            ..merged_attrs,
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
