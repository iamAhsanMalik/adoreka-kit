//! Accessible keyboard-reorderable drag-and-drop list primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    RovingState, aria_bool, data_flag, dom, use_effect_with_cleanup, use_roving_state,
    use_unique_id,
};

#[derive(Clone, Copy)]
struct DndCtx {
    items: Signal<Vec<String>>,
    grabbed: Signal<Option<usize>>,
    grab_snapshot: Signal<Option<(usize, Vec<String>)>>,
    dragging: Signal<Option<usize>>,
    announcement: Signal<String>,
    instructions_id: Signal<String>,
    roving: RovingState,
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
        self.roving.focus_index(to);
        self.announcement.set(format!("Moved {item} to position {} of {len}.", to + 1));
        self.on_reorder.call(list);
    }

    fn toggle_grab(&mut self, index: usize) {
        if *self.grabbed.peek() == Some(index) {
            self.grabbed.set(None);
            self.grab_snapshot.set(None);
            self.announcement.set("Dropped item.".to_string());
        } else {
            let snap = self.items.peek().clone();
            self.grab_snapshot.set(Some((index, snap)));
            self.grabbed.set(Some(index));
            self.announcement.set(format!("Grabbed item at position {}.", index + 1));
        }
    }

    fn cancel_grab(&mut self) {
        if let Some((origin_idx, snap)) = self.grab_snapshot.take() {
            if *self.items.peek() != snap {
                self.items.set(snap.clone());
                self.on_reorder.call(snap);
            }
            self.roving.focus_index(origin_idx);
        }
        self.grabbed.set(None);
        self.announcement.set("Reorder cancelled.".to_string());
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

/// Top-level reorderable list coordinator supporting keyboard Space/Enter + Arrow moves.
#[component]
pub fn Root(props: RootProps) -> Element {
    let items = use_signal(|| props.default_items);
    let grabbed = use_signal(|| None::<usize>);
    let grab_snapshot = use_signal(|| None::<(usize, Vec<String>)>);
    let mut dragging = use_signal(|| None::<usize>);
    let announcement = use_signal(String::new);
    let instructions_id = use_unique_id();
    let roving = use_roving_state(0);
    use_context_provider(|| DndCtx {
        items,
        grabbed,
        grab_snapshot,
        dragging,
        announcement,
        instructions_id,
        roving,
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
    let ctx = use_context::<DndCtx>();
    let desc_id = ctx.instructions_id.read().clone();
    rsx! {
        div {
            role: "list",
            aria_roledescription: "sortable list",
            aria_label: "{props.aria_label}",
            aria_describedby: "{desc_id}",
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

/// Keyboard-reorderable list entry (`role="listitem"`, Space/Enter grabs/drops, Arrows move).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<DndCtx>();
    let item_id = ctx.roving.item_id(props.index);
    ctx.roving.register(props.index, item_id.clone(), false);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { "0" } else { "-1" };
    let is_grabbed = *ctx.grabbed.read() == Some(props.index);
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
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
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
            onkeydown: move |evt: KeyboardEvent| {
                let grabbed_here = *ctx.grabbed.peek() == Some(props.index);
                match evt.key() {
                    Key::Character(ref ch) if ch == " " => {
                        evt.prevent_default();
                        ctx.toggle_grab(props.index);
                    }
                    Key::Named(NamedKey::Enter) => {
                        evt.prevent_default();
                        ctx.toggle_grab(props.index);
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        if grabbed_here {
                            if props.index > 0 {
                                ctx.move_item(props.index, props.index - 1);
                            }
                        } else {
                            ctx.roving.focus_move(props.index, -1, true);
                        }
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        if grabbed_here {
                            let max = ctx.items.peek().len().saturating_sub(1);
                            if props.index < max {
                                ctx.move_item(props.index, props.index + 1);
                            }
                        } else {
                            ctx.roving.focus_move(props.index, 1, true);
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
                    _ => {}
                }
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
    let ctx = use_context::<DndCtx>();
    let id = ctx.instructions_id.read().clone();
    rsx! { div { id: "{id}", "data-slot": "dnd-instructions", ..props.attributes, {props.children} } }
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
            role: "status",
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
