//! Mutators and query helpers on [`DataGridContext`].

use adoreka_grid_core::{AggValue, Combine, Filter, FilterOp, Key};
use dioxus::prelude::*;

use super::{DataGridContext, cell_value_label};
use crate::column::GridDensity;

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
    pub fn toggle_sort(&mut self, col: impl Into<Key>) {
        self.state.write().toggle_sort(col.into());
        self.extra_sorts.write().clear();
    }

    /// Shift-click style multi-sort toggle for `col`.
    pub fn toggle_multi_sort(&mut self, col: impl Into<Key>) {
        let key: Key = col.into();
        let primary_matches = self.state.read().sort().is_some_and(|s| s.key() == key.as_ref());
        if self.state.read().sort().is_none() || primary_matches {
            self.state.write().toggle_sort(key);
            return;
        }
        let mut xs = self.extra_sorts.write();
        match xs.iter().position(|(k, _)| k.as_ref() == key.as_ref()) {
            Some(i) => {
                if xs.get(i).is_some_and(|(_, asc)| *asc) {
                    if let Some((_, asc)) = xs.get_mut(i) {
                        *asc = false;
                    }
                } else {
                    xs.remove(i);
                }
            }
            None => xs.push((key, true)),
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
        self.state.read().sort_dir_for(key).or_else(|| {
            self.extra_sorts.read().iter().find(|(k, _)| k.as_ref() == key).map(|(_, a)| *a)
        })
    }

    /// Sets or clears a column filter predicate matching `(col, op)` and resets to page 0.
    pub fn set_filter(&mut self, col: impl Into<Key>, op: FilterOp, value: impl Into<String>) {
        let key: Key = col.into();
        let val = value.into();
        let valueless = matches!(op, FilterOp::IsEmpty | FilterOp::IsNotEmpty);
        let mut filters = self.filters.write();
        let pos = filters.iter().position(|f| f.key.as_ref() == key.as_ref() && f.op == op);
        if !valueless && val.trim().is_empty() {
            if let Some(idx) = pos {
                filters.remove(idx);
            }
        } else {
            let next = Filter::new(key, op, val);
            if let Some(slot) = pos.and_then(|idx| filters.get_mut(idx)) {
                *slot = next;
            } else {
                filters.push(next);
            }
        }
        drop(filters);
        self.state.write().set_page(0);
    }

    /// Appends an additional [`Filter`] predicate (allowing multiple predicates per column).
    pub fn add_filter(&mut self, filter: Filter) {
        self.filters.write().push(filter);
        self.state.write().set_page(0);
    }

    /// Removes the filter predicate at `index` (if in bounds) and resets to page 0.
    pub fn remove_filter_at(&mut self, index: usize) {
        let mut filters = self.filters.write();
        if index < filters.len() {
            filters.remove(index);
            drop(filters);
            self.state.write().set_page(0);
        }
    }

    /// Updates how active filters combine ([`Combine::All`] = AND, [`Combine::Any`] = OR).
    pub fn set_filter_combine(&mut self, combine: Combine) {
        self.filter_combine.set(combine);
        self.state.write().set_page(0);
    }

    /// Returns the first active filter predicate `(op, value_string)` for `col`, if any.
    pub fn filter_for(&self, col: &str) -> Option<(FilterOp, String)> {
        self.filters
            .read()
            .iter()
            .find(|f| f.key.as_ref() == col)
            .map(|f| (f.op.clone(), cell_value_label(&f.value)))
    }

    /// Clears all filter predicates matching `col` and resets to page 0.
    pub fn clear_filter(&mut self, col: &str) {
        self.filters.write().retain(|f| f.key.as_ref() != col);
        self.state.write().set_page(0);
    }

    /// Clears all active column filters and resets to page 0.
    pub fn clear_filters(&mut self) {
        self.filters.write().clear();
        self.state.write().set_page(0);
    }

    /// Toggles whether `col` is hidden.
    pub fn toggle_column_visibility(&mut self, col: impl Into<Key>) {
        let key: Key = col.into();
        let mut hidden = self.hidden_cols.write();
        if !hidden.remove(&key) {
            hidden.insert(key);
        }
    }

    /// Returns `true` if `col` is currently hidden.
    pub fn is_column_hidden(&self, col: &str) -> bool {
        self.hidden_cols.read().contains(col)
    }

    /// Toggles sticky-left pinning for `col`.
    pub fn toggle_column_pin(&mut self, col: impl Into<Key>) {
        let key: Key = col.into();
        let mut pinned = self.pinned_cols.write();
        if !pinned.remove(&key) {
            pinned.insert(key);
        }
    }

    /// Returns `true` if `col` is currently pinned.
    pub fn is_column_pinned(&self, col: &str) -> bool {
        self.pinned_cols.read().contains(col)
    }

    /// Computes cumulative sticky-left pixel offset for a pinned column inside `visible_keys`.
    pub fn pinned_left_offset(
        &self,
        visible_keys: &[Key],
        target: &str,
        default_width_px: f64,
        leading_px: f64,
    ) -> Option<f64> {
        if !self.is_column_pinned(target) {
            return None;
        }
        let mut offset = leading_px;
        for key in visible_keys {
            if key.as_ref() == target {
                return Some(offset);
            }
            if self.is_column_pinned(key.as_ref()) {
                offset += self.column_width(key.as_ref()).unwrap_or(default_width_px);
            }
        }
        None
    }

    /// Sets a custom width in pixels for `col` (clamped to `64..=800`).
    pub fn set_column_width(&mut self, col: impl Into<Key>, px: f64) {
        if px.is_finite() {
            self.col_widths.write().insert(col.into(), px.clamp(64.0, 800.0));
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

    /// Toggles master-detail expansion state for `row_id`.
    pub fn toggle_row_expanded(&mut self, row_id: &str) {
        let mut expanded = self.expanded_rows.write();
        if !expanded.remove(row_id) {
            expanded.insert(row_id.to_string());
        }
    }

    /// Returns `true` if master-detail content for `row_id` is expanded.
    pub fn is_row_expanded(&self, row_id: &str) -> bool {
        self.expanded_rows.read().contains(row_id)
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
