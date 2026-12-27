//! Framework-agnostic interaction state machine for a data grid.

use std::collections::HashSet;

use crate::query::{Key, QueryModel, Sort};

/// List (tabular row) vs. card (gallery) presentation mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ViewMode {
    /// Tabular row presentation.
    #[default]
    List,
    /// Card or gallery presentation.
    Card,
}

impl ViewMode {
    /// Returns `true` when in [`ViewMode::Card`].
    pub const fn is_card(self) -> bool {
        matches!(self, Self::Card)
    }
}

/// Live interaction controller holding query parameters, row selection, and view mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GridState {
    model: QueryModel,
    selection: HashSet<String>,
    view: ViewMode,
}

impl GridState {
    /// Creates a fresh state with `page_size` (clamped ≥ 1) and initial [`ViewMode`].
    pub fn new(page_size: usize, default_card: bool) -> Self {
        Self {
            model: QueryModel::new(page_size.max(1)),
            selection: HashSet::new(),
            view: if default_card { ViewMode::Card } else { ViewMode::List },
        }
    }

    /// Returns the active [`QueryModel`].
    pub const fn model(&self) -> &QueryModel {
        &self.model
    }

    /// Returns the active search string.
    pub fn search(&self) -> &str {
        &self.model.search
    }

    /// Returns a clone of the active primary sort instruction, if any.
    pub fn sort(&self) -> Option<Sort> {
        self.model.sort.clone()
    }

    /// Returns the zero-based active page index.
    pub const fn page(&self) -> usize {
        self.model.page
    }

    /// Returns the active page size.
    pub const fn page_size(&self) -> usize {
        self.model.page_size
    }

    /// Returns the active [`ViewMode`].
    pub const fn view(&self) -> ViewMode {
        self.view
    }

    /// Returns `Some(true)` if `key` is sorted ascending, `Some(false)` descending, or `None`.
    pub fn sort_dir_for(&self, key: &str) -> Option<bool> {
        self.model.sort.as_ref().filter(|s| s.key() == key).map(|s| s.ascending)
    }

    /// Clears any active sort and resets the page index to `0`.
    pub fn clear_sort(&mut self) {
        if self.model.sort.is_some() {
            self.model.sort = None;
            self.model.page = 0;
        }
    }

    /// Updates the global search term and resets the page index to `0`.
    pub fn set_search(&mut self, query: impl Into<String>) {
        self.model.search = query.into();
        self.model.page = 0;
    }

    /// Clears the global search term and resets the page index to `0`.
    pub fn clear_search(&mut self) {
        self.model.search.clear();
        self.model.page = 0;
    }

    /// Cycles tri-state sort (`unsorted → asc → desc → unsorted`) for `key` and resets page to `0`.
    pub fn toggle_sort(&mut self, key: impl Into<Key>) {
        let key = key.into();
        self.model.sort = match &self.model.sort {
            Some(s) if s.key() == key.as_ref() && s.ascending => Some(Sort::desc(key)),
            Some(s) if s.key() == key.as_ref() && !s.ascending => None,
            _ => Some(Sort::asc(key)),
        };
        self.model.page = 0;
    }

    /// Sets the active presentation [`ViewMode`].
    pub fn set_view(&mut self, view: ViewMode) {
        self.view = view;
    }

    /// Sets the active page index (clamped by the data source on query).
    pub fn set_page(&mut self, page: usize) {
        self.model.page = page;
    }

    /// Advances to the next page while staying inside `0..page_count`.
    pub fn next_page(&mut self, page_count: usize) {
        if self.model.page.saturating_add(1) < page_count {
            self.model.page = self.model.page.saturating_add(1);
        }
    }

    /// Steps back one page without going below `0`.
    pub fn prev_page(&mut self) {
        self.model.page = self.model.page.saturating_sub(1);
    }

    /// Updates rows per page (clamped ≥ 1) and resets the page index to `0`.
    pub fn set_page_size(&mut self, size: usize) {
        self.model.page_size = size.max(1);
        self.model.page = 0;
    }

    /// Returns `true` when `id` is selected.
    pub fn is_selected(&self, id: &str) -> bool {
        self.selection.contains(id)
    }

    /// Returns the number of currently selected rows.
    pub fn selection_count(&self) -> usize {
        self.selection.len()
    }

    /// Returns all selected row IDs (unordered).
    pub fn selected_ids(&self) -> Vec<String> {
        self.selection.iter().cloned().collect()
    }

    /// Returns `true` when `page_ids` is non-empty and every ID is selected.
    pub fn is_page_selected(&self, page_ids: &[String]) -> bool {
        !page_ids.is_empty() && page_ids.iter().all(|id| self.selection.contains(id))
    }

    /// Toggles selection membership for a single row ID.
    pub fn toggle_row(&mut self, id: &str) {
        if !self.selection.remove(id) {
            self.selection.insert(id.to_string());
        }
    }

    /// Deselects all `page_ids` when already fully selected; otherwise selects all of them.
    pub fn toggle_page(&mut self, page_ids: &[String]) {
        if self.is_page_selected(page_ids) {
            for id in page_ids {
                self.selection.remove(id);
            }
        } else {
            for id in page_ids {
                self.selection.insert(id.clone());
            }
        }
    }

    /// Clears all selected row IDs.
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }
}
