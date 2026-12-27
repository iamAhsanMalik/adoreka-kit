//! Shared context for `tag_group` primitives.

use dioxus::prelude::*;

use crate::core::RovingState;

/// Public context shared between tag group roots and child items.
#[derive(Clone, Copy)]
pub struct TagGroupCtx {
    /// Unique identifier for the group label.
    pub label_id: Signal<String>,
    /// Whether multiple tags can be selected simultaneously.
    pub multiple: bool,
    /// Disables all tags in the group.
    pub disabled: ReadSignal<bool>,
    /// Roving keyboard focus controller moving real DOM focus.
    pub roving: RovingState,
    /// Currently focused tag index.
    pub focused_index: Signal<usize>,
    /// Number of registered tag items.
    pub item_count: Signal<usize>,
}

#[derive(Clone, Copy)]
pub(crate) struct TagSelectionCtx<T: Clone + PartialEq + 'static> {
    pub selected: Signal<Vec<T>>,
    pub multiple: bool,
    pub on_change: Callback<Vec<T>>,
    pub on_remove: Callback<T>,
}

#[derive(Clone, Copy)]
pub(crate) struct TagItemDisabledCtx {
    pub disabled: Memo<bool>,
}
