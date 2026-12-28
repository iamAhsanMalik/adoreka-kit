//! Accessible keyboard-reorderable drag-and-drop list primitives.

mod item;

use dioxus::prelude::*;

use crate::core::{
    RovingState, data_flag, dom, use_effect_with_cleanup, use_roving_state, use_unique_id,
};

pub use item::{DropIndicator, DropIndicatorProps, Item, ItemProps};

/// Computes the destination index when dropping `from` onto `target` with midpoint `after` edge.
#[must_use]
pub fn compute_drop_index(from: usize, target: usize, after: bool, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let insert_at = if after { target.saturating_add(1) } else { target };
    let adjusted = if from < insert_at { insert_at.saturating_sub(1) } else { insert_at };
    adjusted.min(len.saturating_sub(1))
}

#[derive(Clone, Copy)]
pub(crate) struct DndCtx {
    pub items: Signal<Vec<String>>,
    pub controlled_items: ReadSignal<Option<Vec<String>>>,
    pub grabbed: Signal<Option<usize>>,
    pub grab_snapshot: Signal<Option<(usize, Vec<String>)>>,
    pub dragging: Signal<Option<usize>>,
    pub drop_target: Signal<Option<(usize, bool)>>,
    pub announcement: Signal<String>,
    pub instructions_id: Signal<String>,
    pub has_instructions: Signal<bool>,
    pub roving: RovingState,
    pub on_reorder: Callback<Vec<String>>,
    pub on_remove: Option<Callback<usize>>,
}

impl DndCtx {
    pub fn current_items(&self) -> Vec<String> {
        self.controlled_items.peek().clone().unwrap_or_else(|| self.items.peek().clone())
    }

    fn set_items_uncontrolled(&mut self, list: Vec<String>) {
        if self.controlled_items.peek().is_none() {
            self.items.set(list);
        }
    }

    fn move_item_inner(&mut self, from: usize, to: usize, keep_grabbed: bool) {
        let mut list = self.current_items();
        if from >= list.len() || to >= list.len() || from == to {
            return;
        }
        let item = list.remove(from);
        list.insert(to, item.clone());
        let len = list.len();
        self.set_items_uncontrolled(list.clone());
        self.grabbed.set(keep_grabbed.then_some(to));
        self.roving.focus_index(to);
        self.announcement.set(format!("Moved {item} to position {} of {len}.", to + 1));
        self.on_reorder.call(list);
    }

    pub fn move_item(&mut self, from: usize, to: usize) {
        self.move_item_inner(from, to, true);
    }

    pub fn move_item_drop(&mut self, from: usize, to: usize) {
        self.move_item_inner(from, to, false);
    }

    pub fn remove_item(&mut self, index: usize, on_remove: Callback<usize>) {
        let mut list = self.current_items();
        if index >= list.len() {
            return;
        }
        let removed = list.remove(index);
        let next_len = list.len();
        self.set_items_uncontrolled(list);
        self.grabbed.set(None);
        self.grab_snapshot.set(None);
        self.drop_target.set(None);
        self.announcement.set(format!("Removed {removed}. {next_len} items remaining."));
        if next_len > 0 {
            self.roving.focus_index(index.min(next_len - 1));
        }
        on_remove.call(index);
    }

    pub fn toggle_grab(&mut self, index: usize) {
        if *self.grabbed.peek() == Some(index) {
            self.grabbed.set(None);
            self.grab_snapshot.set(None);
            self.announcement.set("Dropped item.".to_string());
        } else {
            let snap = self.current_items();
            self.grab_snapshot.set(Some((index, snap)));
            self.grabbed.set(Some(index));
            self.announcement.set(format!("Grabbed item at position {}.", index + 1));
        }
    }

    pub fn cancel_grab(&mut self) {
        if let Some((origin_idx, snap)) = self.grab_snapshot.take() {
            if self.current_items() != snap {
                self.set_items_uncontrolled(snap.clone());
                self.on_reorder.call(snap);
            }
            self.roving.focus_index(origin_idx);
        }
        self.grabbed.set(None);
        self.announcement.set("Reorder cancelled.".to_string());
    }

    pub fn clear_drag(&mut self) {
        self.dragging.set(None);
        self.drop_target.set(None);
    }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Optional controlled ordered list item identifiers.
    #[props(default)]
    pub items: ReadSignal<Option<Vec<String>>>,
    /// Initial ordered list item identifiers when uncontrolled.
    #[props(default)]
    pub default_items: Vec<String>,
    /// Callback invoked after items are reordered.
    #[props(default)]
    pub on_reorder: Callback<Vec<String>>,
    /// Optional callback invoked when an item is removed via `Delete` or `Backspace`.
    #[props(default)]
    pub on_remove: Option<Callback<usize>>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Instructions`], [`LiveRegion`], and [`Items`] elements.
    pub children: Element,
}

/// Top-level reorderable list coordinator supporting keyboard Space/Enter + Arrow moves.
#[component]
pub fn Root(props: RootProps) -> Element {
    let items = use_signal(|| props.items.cloned().unwrap_or(props.default_items));
    let grabbed = use_signal(|| None::<usize>);
    let grab_snapshot = use_signal(|| None::<(usize, Vec<String>)>);
    let dragging = use_signal(|| None::<usize>);
    let drop_target = use_signal(|| None::<(usize, bool)>);
    let announcement = use_signal(String::new);
    let instructions_id = use_unique_id();
    let has_instructions = use_signal(|| false);
    let roving = use_roving_state(0);
    let mut ctx = DndCtx {
        items,
        controlled_items: props.items,
        grabbed,
        grab_snapshot,
        dragging,
        drop_target,
        announcement,
        instructions_id,
        has_instructions,
        roving,
        on_reorder: props.on_reorder,
        on_remove: props.on_remove,
    };
    use_context_provider(|| ctx);
    use_effect_with_cleanup(move || {
        let guard = if dragging.read().is_some() {
            dom::add_document_drag_drop_listener(move || ctx.clear_drag(), move || ctx.clear_drag())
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
    let desc_id = (*ctx.has_instructions.read()).then(|| ctx.instructions_id.read().clone());
    rsx! {
        div {
            role: "list",
            aria_roledescription: "sortable list",
            aria_label: "{props.aria_label}",
            aria_describedby: desc_id,
            "data-slot": "dnd-items",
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
    let mut ctx = use_context::<DndCtx>();
    use_hook(|| {
        // Set synchronously so SSR renders emit aria-describedby on frame one when Instructions precedes Items.
        if !*ctx.has_instructions.peek()
            && let Ok(mut has) = ctx.has_instructions.try_write()
        {
            *has = true;
        }
    });
    use_effect(move || {
        if !*ctx.has_instructions.peek() {
            ctx.has_instructions.set(true);
        }
    });
    dioxus_vdom::use_drop(move || {
        if let Ok(mut has) = ctx.has_instructions.try_write() {
            *has = false;
        }
    });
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
