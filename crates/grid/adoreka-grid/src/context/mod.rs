//! Reactive contexts shared across all compound `adoreka-grid` parts.

mod actions;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use adoreka_grid_core::{AggValue, CellValue, Combine, Filter, GridPage, GridState, Key};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity, SortKeyFn};

/// Formats a [`CellValue`] as a human-readable filter string.
pub(crate) fn cell_value_label(value: &CellValue) -> String {
    match value {
        CellValue::Empty => String::new(),
        CellValue::Bool(b) => b.to_string(),
        CellValue::Int(i) => i.to_string(),
        CellValue::Number(n) => n.to_string(),
        CellValue::Text(s) => s.clone(),
    }
}

/// Non-generic reactive state context shared by every compound Data Grid part.
#[derive(Clone, Copy)]
pub struct DataGridContext {
    /// Core engine state (search, primary sort, page, page size, view mode).
    pub state: Signal<GridState>,
    /// Selected row IDs stored in a dedicated signal so selection toggles avoid re-querying.
    pub selection: Signal<HashSet<String>>,
    /// External loading flag propagated to `aria-busy` and toolbar spinner.
    pub loading: ReadSignal<bool>,
    /// Active per-column filter predicates (supports multiple predicates per column).
    pub filters: Signal<Vec<Filter>>,
    /// Logical combination mode (`All` = AND, `Any` = OR) for active filters.
    pub filter_combine: Signal<Combine>,
    /// Secondary multi-sort clauses (`(column_key, ascending)`).
    pub extra_sorts: Signal<Vec<(Key, bool)>>,
    /// Hidden column keys.
    pub hidden_cols: Signal<HashSet<Key>>,
    /// Pinned (sticky-left) column keys.
    pub pinned_cols: Signal<HashSet<Key>>,
    /// Custom pixel column widths.
    pub col_widths: Signal<HashMap<Key, f64>>,
    /// Collapsed group header keys.
    pub collapsed_groups: Signal<HashSet<String>>,
    /// Expanded master-detail row IDs.
    pub expanded_rows: Signal<HashSet<String>>,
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
