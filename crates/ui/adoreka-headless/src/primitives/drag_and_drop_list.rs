//! Accessible keyboard-reorderable drag-and-drop list primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{data_flag, dom, use_effect_with_cleanup};

#[derive(Clone, Copy)]
struct DndCtx {
    items: Signal<Vec<String>>,
    grabbed: Signal<Option<usize>>,
    dragging: Signal<Option<usize>>,
    announcement: Signal<String>,
    on_reorder: Callback<Vec<String>>,
}

impl DndCtx {
    fn move_item(&mut self, from: usize, to: usize) {
        let mut list = self.items.read().clone();
        if from >= list.len() || to >= list.len() || from == to {
            return;
        }
        let item = list.remove(from);
        list.insert(to, item.clone());
        let len = list.len();
        self.items.set(list.clone());
        self.grabbed.set(Some(to));
        self.announcement.set(format!("Moved {item} to position {} of {len}.", to + 1));
        self.on_reorder.call(list);
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Initial ordered list item identifiers.
    #[props(default)]
    pub default_items: Vec<String>,
    /// Callback invoked after items are reordered.
    #[props(default)]
    pub on_reorder: Callback<Vec<String>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Instructions`], [`LiveRegion`], and [`Items`] elements.
    pub children: Element,
}

/// Top-level reorderable list coordinator supporting keyboard Space + Arrow moves.
#[component]
pub fn Root(props: RootProps) -> Element {
    let items = use_signal(|| props.default_items);
    let grabbed = use_signal(|| None::<usize>);
    let mut dragging = use_signal(|| None::<usize>);
    let announcement = use_signal(String::new);
    use_context_provider(|| DndCtx {
        items,
        grabbed,
        dragging,
        announcement,
        on_reorder: props.on_reorder,
    });
    use_effect_with_cleanup(move || {
        let guard = if dragging.read().is_some() {
            dom::add_document_drag_drop_listener(
                move || dragging.set(None),
                move || dragging.set(None),
            )
        } else {
            None
        };
        move || drop(guard)
    });
    rsx! {
        div {
            "data-slot": "dnd-list",
            "data-grabbing": data_flag(grabbed.read().is_some() || dragging.read().is_some()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Items`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemsProps {
    /// Accessible list label.
    #[props(default = "Reorderable list".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`DropIndicator`] elements.
    pub children: Element,
}

/// Ordered container (`role="list"`).
#[component]
pub fn Items(props: ItemsProps) -> Element {
    rsx! {
        div {
            role: "list",
            aria_label: "{props.aria_label}",
            "data-slot": "dnd-items",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside [`Items`].
    pub index: usize,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item label content.
    pub children: Element,
}

/// Keyboard-reorderable list entry (`role="listitem"`, Space grabs/drops, Arrows move).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<DndCtx>();
    let is_grabbed = *ctx.grabbed.read() == Some(props.index);
    rsx! {
        div {
            role: "listitem",
            tabindex: "0",
            draggable: "true",
            "data-slot": "dnd-item",
            "data-grabbed": data_flag(is_grabbed),
            ondragstart: move |_| {
                ctx.dragging.set(Some(props.index));
                ctx.announcement.set(format!("Dragging item at position {}.", props.index + 1));
            },
            ondragover: move |evt: DragEvent| evt.prevent_default(),
            ondrop: move |evt: DragEvent| {
                evt.prevent_default();
                if let Some(from) = ctx.dragging.take() {
                    ctx.move_item(from, props.index);
                }
            },
            ondragend: move |_| ctx.dragging.set(None),
            onkeydown: move |evt: KeyboardEvent| match evt.key() {
                Key::Character(ref ch) if ch == " " => {
                    evt.prevent_default();
                    let next = if is_grabbed {
                        ctx.announcement.set("Dropped item.".to_string());
                        None
                    } else {
                        ctx.announcement.set(format!("Grabbed item at position {}.", props.index + 1));
                        Some(props.index)
                    };
                    ctx.grabbed.set(next);
                }
                Key::Named(NamedKey::ArrowUp) if is_grabbed && props.index > 0 => {
                    evt.prevent_default();
                    ctx.move_item(props.index, props.index - 1);
                }
                Key::Named(NamedKey::ArrowDown) if is_grabbed => {
                    evt.prevent_default();
                    let max = ctx.items.read().len().saturating_sub(1);
                    if props.index < max {
                        ctx.move_item(props.index, props.index + 1);
                    }
                }
                Key::Named(NamedKey::Escape) if is_grabbed => {
                    ctx.grabbed.set(None);
                    ctx.announcement.set("Reorder cancelled.".to_string());
                }
                _ => {}
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Instructions`].
#[derive(Props, Clone, PartialEq)]
pub struct InstructionsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Keyboard instructions text.
    #[props(default)]
    pub children: Element,
}

/// Assistive-tech instructions describing keyboard reordering shortcuts.
#[component]
pub fn Instructions(props: InstructionsProps) -> Element {
    rsx! { div { "data-slot": "dnd-instructions", ..props.attributes, {props.children} } }
}

/// Props for [`LiveRegion`].
#[derive(Props, Clone, PartialEq)]
pub struct LiveRegionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Assertive ARIA live region announcing grab/move/drop updates.
#[component]
pub fn LiveRegion(props: LiveRegionProps) -> Element {
    let ctx = use_context::<DndCtx>();
    let msg = ctx.announcement.read().clone();
    rsx! {
        div {
            aria_live: "assertive",
            aria_atomic: "true",
            "data-slot": "dnd-live-region",
            ..props.attributes,
            "{msg}"
        }
    }
}

/// Props for [`DropIndicator`].
#[derive(Props, Clone, PartialEq)]
pub struct DropIndicatorProps {
    /// Marks this indicator currently visible.
    #[props(default = false)]
    pub active: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative horizontal drop-target marker.
#[component]
pub fn DropIndicator(props: DropIndicatorProps) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "dnd-drop-indicator",
            "data-active": data_flag(props.active),
            ..props.attributes,
        }
    }
}
