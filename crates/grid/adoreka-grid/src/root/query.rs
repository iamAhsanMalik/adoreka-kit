//! Query construction and layout-restoration helpers for [`super::Root`].

use std::collections::{HashMap, HashSet};

use adoreka_grid_core::{
    ColumnDef, Filter, FilterModel, FilterOp, GridLayout, GridQuery, MultiSort, QueryModel, Sort,
};

use crate::column::GridColumn;

/// Converts [`GridColumn`] metadata into engine [`ColumnDef`] entries.
pub fn engine_columns<T: 'static>(cols: &[GridColumn<T>]) -> Vec<ColumnDef<T>> {
    cols.iter().map(GridColumn::to_column_def).collect()
}

/// Builds a transport-agnostic [`GridQuery`] from reactive grid state.
pub fn build_grid_query<T: 'static, S: std::hash::BuildHasher>(
    cols: &[GridColumn<T>],
    filters: &HashMap<&'static str, (FilterOp, String), S>,
    model: &QueryModel,
    extra_sorts: &[(&'static str, bool)],
) -> GridQuery {
    let mut filter_model = FilterModel::new();
    for (&key, (op, val)) in filters {
        filter_model = filter_model.with(Filter::new(key, op.clone(), val.clone()));
    }
    let mut sort = MultiSort::new();
    if let Some(primary) = model.sort.clone() {
        sort = sort.then(primary);
    }
    for &(key, asc) in extra_sorts {
        sort = sort.then(if asc { Sort::asc(key) } else { Sort::desc(key) });
    }
    let aggregates =
        cols.iter().filter_map(|c| c.aggregate.map(|a| (c.key.to_string(), a))).collect();
    GridQuery {
        search: model.search.clone(),
        filters: filter_model,
        sort,
        page: model.page,
        page_size: model.page_size,
        aggregates,
    }
}

/// Restores hidden columns, pinned columns, and custom pixel widths from an optional snapshot.
pub(super) fn restore_layout<T: 'static>(
    columns: &[GridColumn<T>],
    initial: Option<&GridLayout>,
) -> (HashSet<&'static str>, HashSet<&'static str>, HashMap<&'static str, f64>) {
    let mut hidden = HashSet::new();
    let mut pinned = HashSet::new();
    let mut widths = HashMap::new();
    for col in columns {
        if let Some(px) = col.width_px {
            widths.insert(col.key, px);
        }
        if let Some(lay) = initial {
            if lay.is_hidden(col.key) {
                hidden.insert(col.key);
            }
            if lay.is_pinned(col.key) {
                pinned.insert(col.key);
            }
            if let Some(px) = lay.width_of(col.key) {
                widths.insert(col.key, px);
            }
        }
    }
    (hidden, pinned, widths)
}
