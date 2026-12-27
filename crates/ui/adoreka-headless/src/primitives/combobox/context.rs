//! Shared type-erased and typed contexts plus filter helper for `combobox` primitives.

use std::any::Any;

use dioxus::prelude::*;

use crate::core::RovingState;

/// Case-insensitive substring matcher used by [`super::Root`] by default.
pub fn default_combobox_filter(query: &str, text: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || text.to_lowercase().contains(&q)
}

/// Extracts a human-readable label when `T` is `String` without adding trait bounds on `T`.
pub(crate) fn fallback_label<T: 'static>(val: &T) -> Option<String> {
    (val as &dyn Any).downcast_ref::<String>().cloned()
}

/// Type-erased UI context consumed by `Input`, `Popup`, and `Empty` for any `T`.
#[derive(Clone, Copy)]
pub(crate) struct ComboboxBaseCtx {
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub disabled: ReadSignal<bool>,
    pub query: Signal<String>,
    pub roving: RovingState,
    pub input_id: Signal<String>,
    pub popup_id: Signal<String>,
    pub matched: Signal<Vec<usize>>,
    pub pending_select: Signal<Option<usize>>,
}

impl ComboboxBaseCtx {
    pub fn focused_option_id(self) -> String {
        let pid = self.popup_id.read();
        let idx = *self.roving.focused_index.read();
        format!("{pid}-opt-{idx}")
    }
}

/// Per-item reactive selection context consumed by [`super::ItemIndicator`].
#[derive(Clone, Copy)]
pub(crate) struct ComboboxItemCtx {
    pub selected: Memo<bool>,
}

/// Typed value context consumed only by generic [`super::Item<T>`].
pub(crate) struct ComboboxValueCtx<T: Clone + PartialEq + 'static> {
    pub selected: Signal<Option<T>>,
    pub on_change: Callback<T>,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for ComboboxValueCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for ComboboxValueCtx<T> {}
