//! Individual reorderable item and drop-target indicator for `drag_and_drop_list`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::{DndCtx, compute_drop_index};
use crate::core::{aria_bool, data_flag, dom};

fn handle_item_keydown(mut ctx: DndCtx, index: usize, evt: &KeyboardEvent) {
    let grabbed_here = *ctx.grabbed.peek() == Some(index);
    match evt.key() {
        Key::Character(ref ch) if ch == " " => {
            evt.prevent_default();
            ctx.toggle_grab(index);
        }
        Key::Named(NamedKey::Enter) => {
            evt.prevent_default();
            ctx.toggle_grab(index);
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            if grabbed_here {
                if index > 0 {
                    ctx.move_item(index, index - 1);
                }
            } else {
                ctx.roving.focus_move(index, -1, true);
            }
        }
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            if grabbed_here {
                let max = ctx.current_items().len().saturating_sub(1);
                if index < max {
                    ctx.move_item(index, index + 1);
                }
            } else {
                ctx.roving.focus_move(index, 1, true);
            }
        }
        Key::Named(NamedKey::Home) if !grabbed_here => {
            evt.prevent_default();
            ctx.roving.focus_first();
        }
        Key::Named(NamedKey::End) if !grabbed_here => {
            evt.prevent_default();
            ctx.roving.focus_last();
        }
        Key::Named(NamedKey::Escape) if grabbed_here => {
            evt.prevent_default();
            ctx.cancel_grab();
        }
        Key::Named(NamedKey::Delete | NamedKey::Backspace) => {
            if let Some(on_remove) = ctx.on_remove {
                evt.prevent_default();
                ctx.remove_item(index, on_remove);
            }
        }
        _ => {}
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside [`super::Items`].
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Keyboard-reorderable list entry (`role="listitem"`, Space/Enter grabs/drops, Arrows move).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<DndCtx>();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), false);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { "0" } else { "-1" };
    let is_grabbed = *ctx.grabbed.read() == Some(props.index);
    let drop_edge = match *ctx.drop_target.read() {
        Some((idx, true)) if idx == props.index => Some("bottom"),
        Some((idx, false)) if idx == props.index => Some("top"),
        _ => None,
    };
    let item_id_over = item_id.clone();
    rsx! {
        div {
            id: "{item_id}",
            role: "listitem",
            aria_roledescription: "sortable item",
            aria_grabbed: aria_bool(is_grabbed),
            tabindex: tab_index,
            draggable: "true",
            "data-slot": "dnd-item",
            "data-grabbed": data_flag(is_grabbed),
            "data-drop-edge": drop_edge,
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            ondragstart: move |evt: DragEvent| {
                let _ = evt.data_transfer().set_data("text/plain", &props.index.to_string());
                ctx.dragging.set(Some(props.index));
                ctx.drop_target.set(None);
                ctx.announcement.set(format!("Dragging item at position {}.", props.index + 1));
            },
            ondragover: move |evt: DragEvent| {
                evt.prevent_default();
                let rect = dom::get_element_rect(&item_id_over);
                let is_after = rect.is_some_and(|(_, top, _, height)| {
                    height > 0.0 && evt.client_coordinates().y >= top + height / 2.0
                });
                let next_target = Some((props.index, is_after));
                if *ctx.drop_target.peek() != next_target {
                    ctx.drop_target.set(next_target);
                }
            },
            ondrop: move |evt: DragEvent| {
                evt.prevent_default();
                let raw_target = ctx.drop_target.take();
                if let Some(from) = ctx.dragging.take() {
                    let len = ctx.current_items().len();
                    let to = match raw_target {
                        Some((target_idx, after)) => compute_drop_index(from, target_idx, after, len),
                        None => props.index,
                    };
                    ctx.move_item_drop(from, to);
                }
            },
            ondragend: move |_| ctx.clear_drag(),
            onkeydown: move |evt: KeyboardEvent| handle_item_keydown(ctx, props.index, &evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`DropIndicator`].
#[derive(Props, Clone, PartialEq)]
pub struct DropIndicatorProps {
    /// Marks this indicator currently visible (used when `index` is not specified).
    #[props(default = false)]
    pub active: bool,
    /// Optional item index that activates this indicator automatically from live drag state.
    #[props(default)]
    pub index: Option<usize>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative horizontal drop-target marker.
#[component]
pub fn DropIndicator(props: DropIndicatorProps) -> Element {
    let ctx = try_consume_context::<DndCtx>();
    let target = ctx.and_then(|c| *c.drop_target.read());
    let (is_active, edge) = match (props.index, target) {
        (Some(idx), Some((target_idx, after))) if target_idx == idx => {
            (true, Some(if after { "bottom" } else { "top" }))
        }
        (Some(_), _) => (false, None),
        (None, Some((_, after))) => (props.active, Some(if after { "bottom" } else { "top" })),
        (None, None) => (props.active, None),
    };
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "dnd-drop-indicator",
            "data-active": data_flag(is_active),
            "data-edge": edge,
            ..props.attributes,
        }
    }
}
