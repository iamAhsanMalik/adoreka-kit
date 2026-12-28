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
    pub controlled: Memo<Option<Vec<T>>>,
    pub multiple: bool,
    pub on_change: Callback<Vec<T>>,
    pub on_remove: Callback<T>,
}

impl<T: Clone + PartialEq + 'static> TagSelectionCtx<T> {
    pub fn is_controlled(&self) -> bool {
        self.controlled.peek().is_some()
    }

    pub fn current_selected(&self) -> Vec<T> {
        self.controlled.read().clone().unwrap_or_else(|| self.selected.read().clone())
    }

    pub fn peek_selected(&self) -> Vec<T> {
        self.controlled.peek().clone().unwrap_or_else(|| self.selected.peek().clone())
    }

    pub fn set_selected(&mut self, next: Vec<T>) {
        if !self.is_controlled() {
            self.selected.set(next.clone());
        }
        self.on_change.call(next);
    }

    pub fn remove_value(&mut self, val: &T) {
        let mut next = self.peek_selected();
        let before = next.len();
        next.retain(|item| item != val);
        if next.len() != before {
            self.set_selected(next);
        }
    }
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
    pub has_remove_btn: Signal<bool>,
    pub remove: Callback<()>,
}
