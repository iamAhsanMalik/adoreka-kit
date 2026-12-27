//! Query construction helpers shared by [`crate::use_data_grid`] and [`crate::DataGridController`].

use std::collections::HashMap;

use adoreka_grid_core::{
    Aggregate, ColumnDef, Filter, FilterModel, FilterOp, GridQuery, Key, MultiSort, QueryModel,
    Sort,
};

use crate::column::{SortKeyFn, SortNumFn};

type KeyFnPair<T, R> = (Key, fn(&T) -> R);

/// Compares `(key, fn)` projection lists by key equality and function pointer address.
pub(super) fn same_fn_pairs<T, R>(a: &[KeyFnPair<T, R>], b: &[KeyFnPair<T, R>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
}

/// Builds engine [`ColumnDef`] projections from configured string and numeric callbacks.
pub(super) fn build_column_defs<T>(
    sort_keys: &[(Key, SortKeyFn<T>)],
    sort_nums: &[(Key, SortNumFn<T>)],
) -> Vec<ColumnDef<T>> {
    let mut cols: Vec<ColumnDef<T>> = Vec::with_capacity(sort_keys.len() + sort_nums.len());
    for (k, f) in sort_keys {
        cols.push(ColumnDef::new(k.clone()).sortable(*f));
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
