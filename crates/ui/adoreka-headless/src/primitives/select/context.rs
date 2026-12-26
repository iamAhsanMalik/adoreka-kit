//! Shared reactive context and typeahead matching for `select` primitives.

use dioxus::prelude::*;

pub(crate) struct SelectCtx<T: Clone + PartialEq + 'static> {
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub selected: Signal<Vec<T>>,
    pub multiple: bool,
    pub disabled: ReadSignal<bool>,
    pub popup_id: Signal<String>,
    pub focused_index: Signal<usize>,
    pub item_count: Signal<usize>,
    pub typeahead: Signal<String>,
    pub on_change: Callback<Vec<T>>,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for SelectCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for SelectCtx<T> {}

impl<T: Clone + PartialEq + 'static> SelectCtx<T> {
    pub fn is_selected(&self, val: &T) -> bool {
        self.selected.read().contains(val)
    }

    pub fn select_value(&mut self, val: T) {
        let mut next = self.selected.read().clone();
        if self.multiple {
            if let Some(pos) = next.iter().position(|v| v == &val) {
                next.remove(pos);
            } else {
                next.push(val);
            }
        } else {
            next = vec![val];
            self.set_open.call(false);
        }
        self.selected.set(next.clone());
        self.on_change.call(next);
    }
}
