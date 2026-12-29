//! Configuration builder for the [`crate::use_data_grid`] headless controller hook.

use std::rc::Rc;

use adoreka_grid_core::{Aggregate, DynamicRow, GridPage, Key, ViewMode, dynamic_cell_value};

use crate::column::{KeyedValueFn, SortKeyFn, SortNumFn};

/// Configuration passed to [`crate::use_data_grid`].
#[derive(Clone)]
pub struct HeadlessGridConfig<T: Clone + PartialEq + 'static> {
    /// Backing row slice wrapped in `Rc<[T]>` with O(1) pointer-equality fast path
    /// (prefer `use_memo`/`Signal` for large datasets) and value-equality fallback.
    pub rows: Rc<[T]>,
    /// Extracts a stable string identifier per row.
    pub row_id: fn(&T) -> String,
    /// Optional global search projection function.
    pub search_text: Option<fn(&T) -> String>,
    /// Keyed typed projections enabling monomorphic rows such as [`DynamicRow`].
    pub keyed_values: Vec<(Key, KeyedValueFn<T>)>,
    /// String sort/filter projections keyed by column identifier.
    pub sort_keys: Vec<(Key, SortKeyFn<T>)>,
    /// Numeric sort/filter/aggregate projections keyed by column identifier.
    pub sort_nums: Vec<(Key, SortNumFn<T>)>,
    /// Requested footer aggregates.
    pub aggregates: Vec<(Key, Aggregate)>,
    /// Rows per page (clamped ≥ 1).
    pub page_size: usize,
    /// Initial list vs. card presentation mode.
    pub initial_view: ViewMode,
    /// Optional server-fetched page override for remote grids.
    pub remote_page: Option<GridPage<T>>,
}

impl<T: Clone + PartialEq + 'static> PartialEq for HeadlessGridConfig<T> {
    fn eq(&self, other: &Self) -> bool {
        (Rc::ptr_eq(&self.rows, &other.rows) || self.rows.as_ref() == other.rows.as_ref())
            && std::ptr::fn_addr_eq(self.row_id, other.row_id)
            && crate::column::opt_fn_addr_eq(self.search_text, other.search_text)
            && self.keyed_values.len() == other.keyed_values.len()
            && self
                .keyed_values
                .iter()
                .zip(&other.keyed_values)
                .all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
            && self.sort_keys.len() == other.sort_keys.len()
            && self
                .sort_keys
                .iter()
                .zip(&other.sort_keys)
                .all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
            && self.sort_nums.len() == other.sort_nums.len()
            && self
                .sort_nums
                .iter()
                .zip(&other.sort_nums)
                .all(|((k1, f1), (k2, f2))| k1 == k2 && std::ptr::fn_addr_eq(*f1, *f2))
            && self.aggregates == other.aggregates
            && self.page_size == other.page_size
            && self.initial_view == other.initial_view
            && self.remote_page == other.remote_page
    }
}

impl<T: Clone + PartialEq + 'static> HeadlessGridConfig<T> {
    /// Creates a new headless grid configuration with sensible defaults (`page_size = 10`).
    pub fn new(rows: Rc<[T]>, row_id: fn(&T) -> String) -> Self {
        Self {
            rows,
            row_id,
            search_text: None,
            keyed_values: Vec::new(),
            sort_keys: Vec::new(),
            sort_nums: Vec::new(),
            aggregates: Vec::new(),
            page_size: 10,
            initial_view: ViewMode::List,
            remote_page: None,
        }
    }

    /// Attaches a global search projection function.
    #[must_use]
    pub const fn search_text(mut self, f: fn(&T) -> String) -> Self {
        self.search_text = Some(f);
        self
    }

    /// Registers a keyed typed projection receiving `(row, column_key)`.
    #[must_use]
    pub fn keyed_value(mut self, key: impl Into<Key>, f: KeyedValueFn<T>) -> Self {
        self.keyed_values.push((key.into(), f));
        self
    }

    /// Registers a case-insensitive string sort/filter projection.
    #[must_use]
    pub fn sort_key(mut self, key: impl Into<Key>, f: fn(&T) -> String) -> Self {
        self.sort_keys.push((key.into(), f));
        self
    }

    /// Registers a numeric sort/filter/aggregate projection.
    #[must_use]
    pub fn sort_num(mut self, key: impl Into<Key>, f: fn(&T) -> f64) -> Self {
        self.sort_nums.push((key.into(), f));
        self
    }

    /// Registers a footer aggregate computed over the filtered dataset.
    #[must_use]
    pub fn aggregate(mut self, key: impl Into<Key>, agg: Aggregate) -> Self {
        self.aggregates.push((key.into(), agg));
        self
    }

    /// Sets rows per page (clamped ≥ 1).
    #[must_use]
    pub fn page_size(mut self, size: usize) -> Self {
        self.page_size = size.max(1);
        self
    }

    /// Sets the initial list vs. card [`ViewMode`].
    #[must_use]
    pub const fn initial_view(mut self, view: ViewMode) -> Self {
        self.initial_view = view;
        self
    }

    /// Supplies a server-fetched [`GridPage`] override.
    #[must_use]
    pub fn remote_page(mut self, page: Option<GridPage<T>>) -> Self {
        self.remote_page = page;
        self
    }
}

impl HeadlessGridConfig<DynamicRow> {
    /// Registers a single [`DynamicRow`] column backed by [`dynamic_cell_value`].
    #[must_use]
    pub fn dynamic_column(self, key: impl Into<Key>) -> Self {
        self.keyed_value(key, dynamic_cell_value)
    }

    /// Registers multiple [`DynamicRow`] columns backed by [`dynamic_cell_value`].
    #[must_use]
    pub fn dynamic_columns(mut self, keys: impl IntoIterator<Item = impl Into<Key>>) -> Self {
        for key in keys {
            self = self.dynamic_column(key);
        }
        self
    }
}
