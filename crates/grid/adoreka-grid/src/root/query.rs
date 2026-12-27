//! Query construction and layout-restoration helpers for [`super::Root`].

use std::collections::{HashMap, HashSet};

use adoreka_grid_core::{
    ColumnDef, Combine, Filter, FilterModel, GridLayout, GridQuery, Key, MultiSort, QueryModel,
    Sort,
};

use crate::column::GridColumn;

/// Converts [`GridColumn`] metadata into engine [`ColumnDef`] entries.
pub fn engine_columns<T: 'static>(cols: &[GridColumn<T>]) -> Vec<ColumnDef<T>> {
    cols.iter().map(GridColumn::to_column_def).collect()
}

/// Builds a transport-agnostic [`GridQuery`] from reactive grid state.
pub fn build_grid_query<T: 'static>(
    cols: &[GridColumn<T>],
    filters: &[Filter],
    combine: Combine,
    model: &QueryModel,
    extra_sorts: &[(Key, bool)],
) -> GridQuery {
    let filter_model = FilterModel { filters: filters.to_vec(), combine };
    let mut sort = MultiSort::new();
    if let Some(primary) = model.sort.clone() {
        sort = sort.then(primary);
    }
    for (key, asc) in extra_sorts {
        sort = sort.then(if *asc { Sort::asc(key.clone()) } else { Sort::desc(key.clone()) });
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
) -> (HashSet<Key>, HashSet<Key>, HashMap<Key, f64>) {
    let mut hidden = HashSet::new();
    let mut pinned = HashSet::new();
    let mut widths = HashMap::new();
    for col in columns {
        if let Some(px) = col.width_px {
            widths.insert(col.key.clone(), px);
        }
        if let Some(lay) = initial {
            if lay.is_hidden(col.key.as_ref()) {
                hidden.insert(col.key.clone());
            }
            if lay.is_pinned(col.key.as_ref()) {
                pinned.insert(col.key.clone());
            }
            if let Some(px) = lay.width_of(col.key.as_ref()) {
                widths.insert(col.key.clone(), px);
            }
        }
    }
    (hidden, pinned, widths)
}
