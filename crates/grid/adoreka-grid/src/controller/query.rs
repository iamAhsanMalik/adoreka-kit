//! Query construction helpers shared by [`crate::use_data_grid`] and [`crate::DataGridController`].

use std::collections::HashMap;

use adoreka_grid_core::{
    Aggregate, ColumnDef, Filter, FilterModel, FilterOp, GridQuery, MultiSort, QueryModel, Sort,
};

use crate::column::{SortKeyFn, SortNumFn};

/// Builds engine [`ColumnDef`] projections from configured string and numeric callbacks.
pub(super) fn build_column_defs<T>(
    sort_keys: &[(&'static str, SortKeyFn<T>)],
    sort_nums: &[(&'static str, SortNumFn<T>)],
) -> Vec<ColumnDef<T>> {
    let mut cols: Vec<ColumnDef<T>> = Vec::with_capacity(sort_keys.len() + sort_nums.len());
    for &(k, f) in sort_keys {
        cols.push(ColumnDef::new(k).sortable(f));
    }
    for &(k, f) in sort_nums {
        if let Some(existing) = cols.iter_mut().find(|c| c.key == k) {
            existing.sort_num = Some(f);
        } else {
            cols.push(ColumnDef::new(k).sortable_num(f));
        }
    }
    cols
}

/// Assembles a transport-agnostic [`GridQuery`] from reactive controller signals.
pub(super) fn build_controller_query(
    model: &QueryModel,
    fmap: &HashMap<&'static str, (FilterOp, String)>,
    xs: &[(&'static str, bool)],
    aggs: &[(&'static str, Aggregate)],
) -> GridQuery {
    let mut filters = FilterModel::default();
    for (&k, (op, v)) in fmap {
        filters = filters.with(Filter::new(k, op.clone(), v.clone()));
    }
    let mut sort = MultiSort::new();
    if let Some(s) = model.sort.clone() {
        sort = sort.then(s);
    }
    for &(k, asc) in xs {
        sort = sort.then(if asc { Sort::asc(k) } else { Sort::desc(k) });
    }
    GridQuery {
        search: model.search.clone(),
        filters,
        sort,
        page: model.page,
        page_size: model.page_size,
        aggregates: aggs.iter().map(|&(k, a)| (k.to_string(), a)).collect(),
    }
}
