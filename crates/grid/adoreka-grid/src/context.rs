//! Reactive contexts shared across all compound `adoreka-grid` parts.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use adoreka_grid_core::{AggValue, FilterOp, GridPage, GridState};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity, SortKeyFn};

/// Non-generic reactive state context shared by every compound Data Grid part.
#[derive(Clone, Copy)]
pub struct DataGridContext {
    /// Core engine state (search, primary sort, page, page size, view mode).
    pub state: Signal<GridState>,
    /// Selected row IDs stored in a dedicated signal so selection toggles avoid re-querying.
    pub selection: Signal<HashSet<String>>,
    /// External loading flag propagated to `aria-busy` and toolbar spinner.
    pub loading: ReadSignal<bool>,
    /// Per-column active filter predicates.
    pub filters: Signal<HashMap<&'static str, (FilterOp, String)>>,
    /// Secondary multi-sort clauses (`(column_key, ascending)`).
    pub extra_sorts: Signal<Vec<(&'static str, bool)>>,
    /// Hidden column keys.
    pub hidden_cols: Signal<HashSet<&'static str>>,
    /// Pinned (sticky-left) column keys.
    pub pinned_cols: Signal<HashSet<&'static str>>,
    /// Custom pixel column widths.
    pub col_widths: Signal<HashMap<&'static str, f64>>,
    /// Collapsed group header keys.
    pub collapsed_groups: Signal<HashSet<String>>,
    /// Current vertical scroll offset inside [`crate::Viewport`].
    pub scroll_top: Signal<f64>,
    /// Vertical density preset (`compact`, `comfortable`, `spacious`).
    pub density: Signal<GridDensity>,
    /// Computed column aggregates over the active filtered set.
    pub aggregates: Memo<Vec<(String, AggValue)>>,
    /// Total matching rows across all pages.
    pub total: Memo<usize>,
    /// Zero-based active page index.
    pub page_index: Memo<usize>,
    /// Total number of pages (always ≥ 1).
    pub page_count: Memo<usize>,
    /// Active rows per page.
    pub page_size: Memo<usize>,
    /// Number of visible data columns.
    pub data_col_count: Memo<usize>,
    /// Whether multi-row selection is enabled.
    pub selectable: ReadSignal<bool>,
    /// Row IDs visible on the active page.
    pub visible_row_ids: Memo<Vec<String>>,
    /// Currently focused cell `(row_idx, col_idx)` for roving tabindex.
    pub focus_cell: Signal<Option<(usize, usize)>>,
    /// Whether focus last moved via keyboard navigation.
    pub kbd_nav: Signal<bool>,
    /// Unique DOM identifier assigned to the mounted `<table>`.
    pub grid_dom_id: Signal<String>,
}

impl DataGridContext {
    /// Returns the active global search query.
    pub fn search(&self) -> String {
        self.state.read().search().to_string()
    }

    /// Updates global search text and resets to page 0.
    pub fn set_search(&mut self, query: impl Into<String>) {
        self.state.write().set_search(query);
    }

    /// Cycles tri-state primary sort (`asc → desc → none`) and clears secondary sorts.
    pub fn toggle_sort(&mut self, col: &'static str) {
        self.state.write().toggle_sort(col);
        self.extra_sorts.write().clear();
    }

    /// Shift-click style multi-sort toggle for `col`.
    pub fn toggle_multi_sort(&mut self, col: &'static str) {
        let primary_matches = self.state.read().sort().is_some_and(|s| s.key() == col);
        if self.state.read().sort().is_none() || primary_matches {
            self.state.write().toggle_sort(col);
            return;
        }
        let mut xs = self.extra_sorts.write();
        match xs.iter().position(|(k, _)| *k == col) {
            Some(i) if xs[i].1 => xs[i].1 = false,
            Some(i) => {
                xs.remove(i);
            }
            None => xs.push((col, true)),
        }
        self.state.write().set_page(0);
    }

    /// Clears all primary and secondary sorts while preserving search and selection.
    pub fn clear_sorts(&mut self) {
        self.state.write().clear_sort();
        self.extra_sorts.write().clear();
    }

    /// Returns `Some(true)` for ascending, `Some(false)` for descending, or `None`.
    pub fn sort_dir_for(&self, key: &str) -> Option<bool> {
        self.state
            .read()
            .sort_dir_for(key)
            .or_else(|| self.extra_sorts.read().iter().find(|(k, _)| *k == key).map(|(_, a)| *a))
    }

    /// Sets or clears a column filter predicate and resets to page 0.
    pub fn set_filter(&mut self, col: &'static str, op: FilterOp, value: impl Into<String>) {
        let val = value.into();
        let valueless = matches!(op, FilterOp::IsEmpty | FilterOp::IsNotEmpty);
        if !valueless && val.trim().is_empty() {
            self.filters.write().remove(col);
        } else {
            self.filters.write().insert(col, (op, val));
        }
        self.state.write().set_page(0);
    }

    /// Clears a single column filter and resets to page 0.
    pub fn clear_filter(&mut self, col: &'static str) {
        self.filters.write().remove(col);
        self.state.write().set_page(0);
    }

    /// Clears all active column filters and resets to page 0.
    pub fn clear_filters(&mut self) {
        self.filters.write().clear();
        self.state.write().set_page(0);
    }

    /// Toggles whether `col` is hidden.
    pub fn toggle_column_visibility(&mut self, col: &'static str) {
        let mut hidden = self.hidden_cols.write();
        if !hidden.remove(col) {
            hidden.insert(col);
        }
    }

    /// Returns `true` if `col` is currently hidden.
    pub fn is_column_hidden(&self, col: &str) -> bool {
        self.hidden_cols.read().contains(col)
    }

    /// Toggles sticky-left pinning for `col`.
    pub fn toggle_column_pin(&mut self, col: &'static str) {
        let mut pinned = self.pinned_cols.write();
        if !pinned.remove(col) {
            pinned.insert(col);
        }
    }

    /// Returns `true` if `col` is currently pinned.
    pub fn is_column_pinned(&self, col: &str) -> bool {
        self.pinned_cols.read().contains(col)
    }

    /// Computes cumulative sticky-left pixel offset for a pinned column inside `visible_keys`.
    pub fn pinned_left_offset(
        &self,
        visible_keys: &[&str],
        target: &str,
        default_width_px: f64,
        leading_px: f64,
    ) -> Option<f64> {
        if !self.is_column_pinned(target) {
            return None;
        }
        let mut offset = leading_px;
        for &key in visible_keys {
            if key == target {
                return Some(offset);
            }
            if self.is_column_pinned(key) {
                offset += self.column_width(key).unwrap_or(default_width_px);
            }
        }
        None
    }

    /// Sets a custom width in pixels for `col` (clamped to `48..=2000`).
    pub fn set_column_width(&mut self, col: &'static str, px: f64) {
        if px.is_finite() {
            self.col_widths.write().insert(col, px.clamp(48.0, 2000.0));
        }
    }

    /// Returns the custom pixel width for `col`, if set.
    pub fn column_width(&self, col: &str) -> Option<f64> {
        self.col_widths.read().get(col).copied()
    }

    /// Resets hidden columns, pinned columns, and custom widths to defaults.
    pub fn reset_layout(&mut self) {
        self.hidden_cols.write().clear();
        self.pinned_cols.write().clear();
        self.col_widths.write().clear();
    }

    /// Toggles collapse state for a group header key.
    pub fn toggle_group(&mut self, group_key: &str) {
        let mut groups = self.collapsed_groups.write();
        if !groups.remove(group_key) {
            groups.insert(group_key.to_string());
        }
    }

    /// Returns `true` if `group_key` is collapsed.
    pub fn is_group_collapsed(&self, group_key: &str) -> bool {
        self.collapsed_groups.read().contains(group_key)
    }

    /// Looks up the computed footer aggregate for column `key`.
    pub fn aggregate_for(&self, key: &str) -> Option<AggValue> {
        self.aggregates.read().iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// Toggles selection for a single row ID.
    pub fn toggle_row(&mut self, id: &str) {
        let mut sel = self.selection.write();
        if !sel.remove(id) {
            sel.insert(id.to_owned());
        }
    }

    /// Returns `true` when `id` is selected.
    pub fn is_selected(&self, id: &str) -> bool {
        self.selection.read().contains(id)
    }

    /// Toggles selection for every row visible on the current page.
    pub fn toggle_visible_page(&mut self) {
        let ids = self.visible_row_ids.read().clone();
        let all_sel = {
            let sel = self.selection.read();
            !ids.is_empty() && ids.iter().all(|id| sel.contains(id))
        };
        let mut sel = self.selection.write();
        if all_sel {
            for id in &ids {
                sel.remove(id);
            }
        } else {
            for id in ids {
                sel.insert(id);
            }
        }
    }

    /// Returns `true` when every visible row on the active page is selected.
    pub fn all_visible_selected(&self) -> bool {
        let ids = self.visible_row_ids.read();
        let sel = self.selection.read();
        !ids.is_empty() && ids.iter().all(|id| sel.contains(id))
    }

    /// Returns the total number of selected rows across all pages.
    pub fn selected_count(&self) -> usize {
        self.selection.read().len()
    }

    /// Steps back one page if available.
    pub fn prev_page(&mut self) {
        self.state.write().prev_page();
    }

    /// Steps forward one page if available.
    pub fn next_page(&mut self) {
        let count = *self.page_count.read();
        self.state.write().next_page(count);
    }

    /// Jumps to a clamped zero-based page index.
    pub fn set_page(&mut self, page: usize) {
        let max_page = self.page_count.read().saturating_sub(1);
        self.state.write().set_page(page.min(max_page));
    }

    /// Updates rows per page (clamped ≥ 1) and resets to page 0.
    pub fn set_page_size(&mut self, size: usize) {
        self.state.write().set_page_size(size.max(1));
    }

    /// Returns the active vertical row density preset.
    pub fn density(&self) -> GridDensity {
        *self.density.read()
    }

    /// Updates the active vertical row density preset.
    pub fn set_density(&mut self, density: GridDensity) {
        self.density.set(density);
    }
}

/// Typed reactive page context exposed by [`crate::Root`] for rendering rows and full CSV export.
#[derive(Clone, Copy)]
pub struct DataGridRowsContext<T: Clone + PartialEq + 'static> {
    /// Active materialized or remote page.
    pub page: Memo<GridPage<T>>,
    /// Active column definitions.
    pub columns: Signal<Vec<GridColumn<T>>>,
    /// Full backing row slice enabling zero-clone virtualization and full CSV export.
    pub rows: Signal<Rc<[T]>>,
    /// Filtered/sorted row indices in local mode (empty in remote mode).
    pub filtered_indices: Memo<Rc<[usize]>>,
    /// Optional global search projection function.
    pub search_text: Option<SortKeyFn<T>>,
}

/// Retrieves [`DataGridContext`] inside a [`crate::Root`] subtree.
pub fn use_data_grid_context() -> DataGridContext {
    use_context::<DataGridContext>()
}

/// Retrieves [`DataGridRowsContext<T>`] inside a [`crate::Root`] subtree.
pub fn use_data_grid_rows<T: Clone + PartialEq + 'static>() -> DataGridRowsContext<T> {
    use_context::<DataGridRowsContext<T>>()
}
