//! Query construction helpers shared by [`crate::use_data_grid`] and [`crate::DataGridController`].

use std::collections::HashMap;
use std::rc::Rc;

use adoreka_grid_core::{
    Aggregate, ColumnDef, DynamicRow, ExportData, Filter, FilterModel, FilterOp, GridQuery, Key,
    LocalProvider, MultiSort, QueryModel, Sort, to_csv,
};
use dioxus::prelude::ReadableExt;

use super::DataGridController;
use crate::column::{KeyedValueFn, SortKeyFn, SortNumFn};

type KeyFnPair<T, R> = (Key, fn(&T) -> R);
type KeyedFnPair<T, R> = (Key, fn(&T, &str) -> R);

/// Compares `(key, fn)` projection lists by key equality and function pointer address.
pub(super) fn same_fn_pairs<T, R>(a: &[KeyFnPair<T, R>], b: &[KeyFnPair<T, R>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
}

/// Compares `(key, keyed_fn)` projection lists by key equality and function pointer address.
pub(super) fn same_keyed_fn_pairs<T, R>(a: &[KeyedFnPair<T, R>], b: &[KeyedFnPair<T, R>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
}

/// Builds engine [`ColumnDef`] projections from configured keyed, string, and numeric callbacks.
pub(super) fn build_column_defs<T>(
    keyed_values: &[(Key, KeyedValueFn<T>)],
    sort_keys: &[(Key, SortKeyFn<T>)],
    sort_nums: &[(Key, SortNumFn<T>)],
) -> Vec<ColumnDef<T>> {
    let mut cols: Vec<ColumnDef<T>> =
        Vec::with_capacity(keyed_values.len() + sort_keys.len() + sort_nums.len());
    for (k, f) in keyed_values {
        cols.push(ColumnDef::new(k.clone()).keyed(*f));
    }
    for (k, f) in sort_keys {
        if let Some(existing) = cols.iter_mut().find(|c| c.key.as_ref() == k.as_ref()) {
            existing.sort_key = Some(*f);
        } else {
            cols.push(ColumnDef::new(k.clone()).sortable(*f));
        }
    }
    for (k, f) in sort_nums {
        if let Some(existing) = cols.iter_mut().find(|c| c.key.as_ref() == k.as_ref()) {
            existing.sort_num = Some(*f);
        } else {
            cols.push(ColumnDef::new(k.clone()).sortable_num(*f));
        }
    }
    cols
}

impl<T: Clone + PartialEq + 'static> DataGridController<T> {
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
        let cols = build_column_defs(
            &self.keyed_values.read(),
            &self.sort_keys.read(),
            &self.sort_nums.read(),
        );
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
}

impl DataGridController<DynamicRow> {
    /// Exports **all matching dynamic rows** across every page as RFC 4180 CSV using
    /// `(header_label, column_key)` pairs.
    pub fn export_csv_dynamic(&self, columns: &[(&str, &str)]) -> String {
        let rows_rc = Rc::clone(&self.rows_sig.read());
        let cols = build_column_defs(
            &self.keyed_values.read(),
            &self.sort_keys.read(),
            &self.sort_nums.read(),
        );
        let indices = LocalProvider::new(Rc::clone(&rows_rc), &cols)
            .search_opt(*self.search_text.read())
            .filtered_indices(&self.current_query());
        let data = ExportData {
            headers: columns.iter().map(|(h, _)| (*h).to_string()).collect(),
            rows: indices
                .into_iter()
                .filter_map(|i| rows_rc.get(i))
                .map(|row| columns.iter().map(|(_, key)| row.text(key)).collect())
                .collect(),
            title: String::new(),
        };
        to_csv(&data)
    }
}

/// Assembles a transport-agnostic [`GridQuery`] from reactive controller signals.
pub(super) fn build_controller_query(
    model: &QueryModel,
    fmap: &HashMap<Key, (FilterOp, String)>,
    xs: &[(Key, bool)],
    aggs: &[(Key, Aggregate)],
    group_by: Option<&str>,
) -> GridQuery {
    let mut filters = FilterModel::default();
    for (k, (op, v)) in fmap {
        filters = filters.with(Filter::new(k.clone(), op.clone(), v.clone()));
    }
    let mut sort = MultiSort::new();
    if let Some(g) = group_by {
        sort = sort.then(Sort::asc(g.to_string()));
    }
    if let Some(s) = model.sort.clone()
        && group_by.is_none_or(|g| s.key() != g)
    {
        sort = sort.then(s);
    }
    for (k, asc) in xs {
        if group_by.is_none_or(|g| k.as_ref() != g) {
            sort = sort.then(if *asc { Sort::asc(k.clone()) } else { Sort::desc(k.clone()) });
        }
    }
    GridQuery {
        search: model.search.clone(),
        filters,
        sort,
        page: model.page,
        page_size: model.page_size,
        aggregates: aggs.iter().map(|(k, a)| (k.to_string(), *a)).collect(),
    }
}
