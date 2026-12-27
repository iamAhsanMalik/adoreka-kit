//! Pure headless [`use_data_grid`] controller hook for custom consumer-owned layouts.

pub mod config;
mod query;

use std::collections::HashMap;
use std::rc::Rc;

use adoreka_grid_core::{
    AggValue, Aggregate, DataProvider, ExportData, FilterOp, GridPage, GridQuery, GridState, Key,
    LocalProvider, ViewMode, to_csv,
};
use dioxus::prelude::*;

pub use config::HeadlessGridConfig;
use query::{build_column_defs, build_controller_query, same_fn_pairs};

use crate::column::{SortKeyFn, SortNumFn, opt_fn_addr_eq};

/// Reactive controller returned by [`use_data_grid`].
#[derive(Clone, Copy)]
pub struct DataGridController<T: Clone + PartialEq + 'static> {
    state: Signal<GridState>,
    filters: Signal<HashMap<Key, (FilterOp, String)>>,
    extra_sorts: Signal<Vec<(Key, bool)>>,
    group_by: Signal<Option<Key>>,
    rows_sig: Signal<Rc<[T]>>,
    search_text: Signal<Option<SortKeyFn<T>>>,
    sort_keys: Signal<Vec<(Key, SortKeyFn<T>)>>,
    sort_nums: Signal<Vec<(Key, SortNumFn<T>)>>,
    aggregates_cfg: Signal<Vec<(Key, Aggregate)>>,
    page_memo: Memo<GridPage<T>>,
}

impl<T: Clone + PartialEq + 'static> DataGridController<T> {
    /// Returns the visible rows on the current page.
    pub fn page_rows(&self) -> Vec<T> {
        self.page_memo.read().rows.clone()
    }

    /// Returns total matching rows across all pages.
    pub fn total(&self) -> usize {
        self.page_memo.read().total
    }

    /// Returns the zero-based current page index.
    pub fn page(&self) -> usize {
        self.state.read().page()
    }

    /// Returns the active page size.
    pub fn page_size(&self) -> usize {
        self.state.read().page_size()
    }

    /// Returns total page count (always ≥ 1).
    pub fn page_count(&self) -> usize {
        self.page_memo.read().page_count
    }

    /// Returns all computed footer aggregates.
    pub fn aggregates(&self) -> Vec<(String, AggValue)> {
        self.page_memo.read().aggregates.clone()
    }

    /// Looks up a single column aggregate result by key.
    pub fn aggregate_for(&self, key: &str) -> Option<AggValue> {
        self.page_memo.read().aggregates.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// Returns the active search query string.
    pub fn search(&self) -> String {
        self.state.read().search().to_string()
    }

    /// Updates the global search term and resets to page 0.
    pub fn set_search(&mut self, query: impl Into<String>) {
        self.state.write().set_search(query);
    }

    /// Returns `Some(true)` for ascending, `Some(false)` for descending, or `None`.
    pub fn sort_dir_for(&self, key: &str) -> Option<bool> {
        self.state.read().sort_dir_for(key).or_else(|| {
            self.extra_sorts.read().iter().find(|(k, _)| k.as_ref() == key).map(|(_, a)| *a)
        })
    }

    /// Returns active secondary sort clauses.
    pub fn extra_sorts(&self) -> Vec<(Key, bool)> {
        self.extra_sorts.read().clone()
    }

    /// Cycles tri-state primary sort on `col` and clears secondary sorts.
    pub fn toggle_sort(&mut self, col: impl Into<Key>) {
        self.state.write().toggle_sort(col.into());
        self.extra_sorts.write().clear();
    }

    /// Shift-click multi-sort toggle for `col`.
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

    /// Clears all sorts while preserving search and selection.
    pub fn clear_sorts(&mut self) {
        self.state.write().clear_sort();
        self.extra_sorts.write().clear();
    }

    /// Sets or clears a per-column filter predicate and resets to page 0.
    pub fn set_filter(&mut self, col: impl Into<Key>, op: FilterOp, value: impl Into<String>) {
        let key: Key = col.into();
        let val = value.into();
        let valueless = matches!(op, FilterOp::IsEmpty | FilterOp::IsNotEmpty);
        if !valueless && val.trim().is_empty() {
            self.filters.write().remove(&key);
        } else {
            self.filters.write().insert(key, (op, val));
        }
        self.state.write().set_page(0);
    }

    /// Removes one column filter and resets to page 0.
    pub fn clear_filter(&mut self, col: &str) {
        self.filters.write().remove(col);
        self.state.write().set_page(0);
    }

    /// Removes all column filters and resets to page 0.
    pub fn clear_filters(&mut self) {
        self.filters.write().clear();
        self.state.write().set_page(0);
    }

    /// Returns the active filter predicate for `col`, if any.
    pub fn filter_for(&self, col: &str) -> Option<(FilterOp, String)> {
        self.filters.read().get(col).cloned()
    }

    /// Returns the count of active column filters.
    pub fn active_filter_count(&self) -> usize {
        self.filters.read().len()
    }

    /// Returns the active group-by column key, if any.
    pub fn group_by(&self) -> Option<Key> {
        self.group_by.read().clone()
    }

    /// Sets the active group-by column key.
    pub fn set_group_by(&mut self, col: Option<Key>) {
        self.group_by.set(col);
    }

    /// Sets the zero-based page index.
    pub fn set_page(&mut self, page: usize) {
        self.state.write().set_page(page);
    }

    /// Advances to the next page within bounds.
    pub fn next_page(&mut self) {
        let count = self.page_count();
        self.state.write().next_page(count);
    }

    /// Steps back one page within bounds.
    pub fn prev_page(&mut self) {
        self.state.write().prev_page();
    }

    /// Updates page size (clamped ≥ 1) and resets to page 0.
    pub fn set_page_size(&mut self, size: usize) {
        self.state.write().set_page_size(size.max(1));
    }

    /// Returns `true` when `id` is selected.
    pub fn is_selected(&self, id: &str) -> bool {
        self.state.read().is_selected(id)
    }

    /// Returns all selected row IDs (unordered).
    pub fn selected_ids(&self) -> Vec<String> {
        self.state.read().selected_ids()
    }

    /// Returns the number of selected rows.
    pub fn selected_count(&self) -> usize {
        self.state.read().selection_count()
    }

    /// Toggles selection for one row ID.
    pub fn toggle_row(&mut self, id: &str) {
        self.state.write().toggle_row(id);
    }

    /// Toggles selection for all IDs on a page.
    pub fn toggle_page(&mut self, page_ids: &[String]) {
        self.state.write().toggle_page(page_ids);
    }

    /// Clears all selected rows.
    pub fn clear_selection(&mut self) {
        self.state.write().clear_selection();
    }

    /// Returns the active list vs. card [`ViewMode`].
    pub fn view_mode(&self) -> ViewMode {
        self.state.read().view()
    }

    /// Updates the active [`ViewMode`].
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.state.write().set_view(mode);
    }

    /// Toggles between [`ViewMode::List`] and [`ViewMode::Card`].
    pub fn toggle_view_mode(&mut self) {
        let next = if self.view_mode().is_card() { ViewMode::List } else { ViewMode::Card };
        self.state.write().set_view(next);
    }

    /// Builds the transport-agnostic [`GridQuery`] matching the current controller state.
    pub fn current_query(&self) -> GridQuery {
        let gb = self.group_by.read();
        build_controller_query(
            self.state.read().model(),
            &self.filters.read(),
            &self.extra_sorts.read(),
            &self.aggregates_cfg.read(),
            gb.as_deref(),
        )
    }

    /// Exports **all matching rows** across every page as RFC 4180 CSV without cloning off-page rows.
    pub fn export_csv(&self, columns: &[(&str, SortKeyFn<T>)]) -> String {
        let rows_rc = Rc::clone(&self.rows_sig.read());
        let cols = build_column_defs(&self.sort_keys.read(), &self.sort_nums.read());
        let indices = LocalProvider::new(Rc::clone(&rows_rc), &cols)
            .search_opt(*self.search_text.read())
            .filtered_indices(&self.current_query());
        let data = ExportData {
            headers: columns.iter().map(|(h, _)| (*h).to_string()).collect(),
            rows: indices
                .into_iter()
                .filter_map(|i| rows_rc.get(i))
                .map(|row| columns.iter().map(|(_, f)| f(row)).collect())
                .collect(),
            title: String::new(),
        };
        to_csv(&data)
    }

    /// Returns direct access to the underlying [`GridState`] signal.
    pub const fn state(&self) -> Signal<GridState> {
        self.state
    }
}

/// Mounts a pure headless Data Grid controller hook with zero default DOM markup.
// Passing config by value matches Dioxus hook ergonomics for inline builder chains.
#[allow(clippy::needless_pass_by_value)]
pub fn use_data_grid<T: Clone + PartialEq + 'static>(
    config: HeadlessGridConfig<T>,
) -> DataGridController<T> {
    let default_card = config.initial_view.is_card();
    let page_size = config.page_size.max(1);
    let state = use_signal(move || GridState::new(page_size, default_card));
    let filters = use_signal(HashMap::<Key, (FilterOp, String)>::new);
    let extra_sorts = use_signal(Vec::<(Key, bool)>::new);
    let group_by = use_signal(|| None::<Key>);

    let mut rows_sig = use_signal(|| Rc::clone(&config.rows));
    if !Rc::ptr_eq(&rows_sig.peek(), &config.rows) {
        rows_sig.set(Rc::clone(&config.rows));
    }
    let mut sort_keys = use_signal(|| config.sort_keys.clone());
    if !same_fn_pairs(&sort_keys.peek(), &config.sort_keys) {
        sort_keys.set(config.sort_keys.clone());
    }
    let mut sort_nums = use_signal(|| config.sort_nums.clone());
    if !same_fn_pairs(&sort_nums.peek(), &config.sort_nums) {
        sort_nums.set(config.sort_nums.clone());
    }
    let mut aggregates_cfg = use_signal(|| config.aggregates.clone());
    if *aggregates_cfg.peek() != config.aggregates {
        aggregates_cfg.set(config.aggregates.clone());
    }
    let mut remote_sig = use_signal(|| config.remote_page.clone());
    if *remote_sig.peek() != config.remote_page {
        remote_sig.set(config.remote_page.clone());
    }
    let mut search_text = use_signal(|| config.search_text);
    if !opt_fn_addr_eq(*search_text.peek(), config.search_text) {
        search_text.set(config.search_text);
    }

    let query_model = use_memo(move || state.read().model().clone());
    let page_memo = use_memo(move || {
        if let Some(rp) = remote_sig.read().clone() {
            return rp;
        }
        let cols = build_column_defs(&sort_keys.read(), &sort_nums.read());
        let gb = group_by.read();
        let q = build_controller_query(
            &query_model.read(),
            &filters.read(),
            &extra_sorts.read(),
            &aggregates_cfg.read(),
            gb.as_deref(),
        );
        LocalProvider::new(Rc::clone(&rows_sig.read()), &cols)
            .search_opt(*search_text.read())
            .query(&q)
    });

    DataGridController {
        state,
        filters,
        extra_sorts,
        group_by,
        rows_sig,
        search_text,
        sort_keys,
        sort_nums,
        aggregates_cfg,
        page_memo,
    }
}
