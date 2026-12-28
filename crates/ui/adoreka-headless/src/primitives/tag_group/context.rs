//! Shared context for `tag_group` primitives.

use dioxus::prelude::*;

use crate::core::RovingState;

/// Public context shared between tag group roots and child items.
#[derive(Clone, Copy)]
pub struct TagGroupCtx {
    /// Unique identifier for the group label.
    pub label_id: Signal<String>,
    /// Whether a [`super::Label`] is currently mounted inside the group.
    pub has_label: Signal<bool>,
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

pub(crate) struct TagSelectionCtx<T: Clone + PartialEq + 'static> {
    pub selected: Signal<Vec<T>>,
    pub multiple: bool,
    pub on_change: Callback<Vec<T>>,
    pub on_remove: Callback<T>,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for TagSelectionCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for TagSelectionCtx<T> {}

#[derive(Clone, Copy)]
pub(crate) struct TagItemCtx {
    pub disabled: Memo<bool>,
    pub remove: Callback<()>,
}
