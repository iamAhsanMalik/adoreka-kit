//! Shared state and substring filter helper for `combobox` primitives.

use dioxus::prelude::*;

/// Case-insensitive substring matcher used by [`super::Root`] by default.
pub fn default_combobox_filter(query: &str, text: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || text.to_lowercase().contains(&q)
}

#[derive(Clone, Copy)]
pub(crate) struct ComboboxCtx<T: Clone + PartialEq + 'static> {
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub query: Signal<String>,
    pub selected: Signal<Option<T>>,
    pub focused_index: Signal<usize>,
    pub item_count: Signal<usize>,
    pub popup_id: Signal<String>,
    pub on_change: Callback<T>,
}

impl<T: Clone + PartialEq + 'static> ComboboxCtx<T> {
    pub fn focused_option_id(&self) -> String {
        let pid = self.popup_id.read();
        let idx = *self.focused_index.read();
        format!("{pid}-opt-{idx}")
    }
}
