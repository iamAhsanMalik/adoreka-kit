//! Base query vocabulary, column value projections, and [`DataSource`] implementations.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use crate::value::{CellValue, contains_ignore_case};

/// Owned-or-borrowed column key matching `&'static str` in-process and owned strings over serde.
pub type Key = Cow<'static, str>;

/// A single-column sort instruction.
#[derive(Clone, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Sort {
    /// Column key being sorted.
    pub key: Key,
    /// `true` for ascending order, `false` for descending order.
    pub ascending: bool,
}

impl Sort {
    /// Creates a sort specification for `key` and direction `ascending`.
    pub fn new(key: impl Into<Key>, ascending: bool) -> Self {
        Self { key: key.into(), ascending }
    }

    /// Creates an ascending sort on `key`.
    pub fn asc(key: impl Into<Key>) -> Self {
        Self::new(key, true)
    }

    /// Creates a descending sort on `key`.
    pub fn desc(key: impl Into<Key>) -> Self {
        Self::new(key, false)
    }

    /// Returns the sort column key as a string slice.
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// Complete base description of a grid view: global search, active sort, and page window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct QueryModel {
    /// Global search query string (trimmed empty means no search filter).
    pub search: String,
    /// Active single-column sort, if any.
    pub sort: Option<Sort>,
    /// Zero-based page index (clamped by the data source).
    pub page: usize,
    /// Rows per page (clamped to at least 1 by the data source).
    pub page_size: usize,
}

impl QueryModel {
    /// Creates a first-page query model with no search or sort.
    pub fn new(page_size: usize) -> Self {
        Self { search: String::new(), sort: None, page: 0, page_size }
    }

    /// Sets the global search term.
    #[must_use]
    pub fn with_search(mut self, query: impl Into<String>) -> Self {
        self.search = query.into();
        self
    }

    /// Sets the active sort instruction.
    #[must_use]
    pub fn with_sort(mut self, sort: Sort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Sets the zero-based page index.
    #[must_use]
    pub fn with_page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }
}

/// Data-relevant projection metadata for one column (independent of UI rendering).
///
/// Projection precedence is `value` (typed [`CellValue`]) → `keyed_value` → `sort_num` → `sort_key`.
pub struct ColumnDef<T> {
    /// Stable column identifier matching [`Sort::key`] and filter keys.
    pub key: Key,
    /// Preferred typed [`CellValue`] projection (allocation-light comparisons).
    pub value: Option<fn(&T) -> CellValue>,
    /// Keyed typed [`CellValue`] projection enabling monomorphic row types such as [`crate::DynamicRow`].
    pub keyed_value: Option<fn(&T, &str) -> CellValue>,
    /// Legacy case-insensitive string projection.
    pub sort_key: Option<fn(&T) -> String>,
    /// Legacy numeric projection (wins over `sort_key`).
    pub sort_num: Option<fn(&T) -> f64>,
}

impl<T> ColumnDef<T> {
    /// Creates a column definition with no projections attached.
    pub fn new(key: impl Into<Key>) -> Self {
        Self { key: key.into(), value: None, keyed_value: None, sort_key: None, sort_num: None }
    }

    /// Attaches a typed [`CellValue`] projection (takes precedence over legacy keys).
    #[must_use]
    pub fn typed(mut self, f: fn(&T) -> CellValue) -> Self {
        self.value = Some(f);
        self
    }

    /// Attaches a keyed typed [`CellValue`] projection receiving `(row, self.key)`.
    #[must_use]
    pub const fn keyed(mut self, f: fn(&T, &str) -> CellValue) -> Self {
        self.keyed_value = Some(f);
        self
    }

    /// Attaches a case-insensitive string projection.
    #[must_use]
    pub fn sortable(mut self, f: fn(&T) -> String) -> Self {
        self.sort_key = Some(f);
        self
    }

    /// Attaches a numeric projection (takes precedence over `sort_key`).
    #[must_use]
    pub fn sortable_num(mut self, f: fn(&T) -> f64) -> Self {
        self.sort_num = Some(f);
        self
    }

    /// Returns `true` when at least one projection function is attached.
    pub const fn has_projection(&self) -> bool {
        self.value.is_some()
            || self.keyed_value.is_some()
            || self.sort_num.is_some()
            || self.sort_key.is_some()
    }

    /// Projects a single row into a [`CellValue`] using standard precedence.
    pub fn project(&self, row: &T) -> CellValue {
        if let Some(v) = self.value {
            v(row)
        } else if let Some(kv) = self.keyed_value {
            kv(row, self.key.as_ref())
        } else if let Some(n) = self.sort_num {
            CellValue::Number(n(row))
        } else if let Some(s) = self.sort_key {
            CellValue::Text(s(row))
        } else {
            CellValue::Empty
        }
    }
}

impl<T> Clone for ColumnDef<T> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            value: self.value,
            keyed_value: self.keyed_value,
            sort_key: self.sort_key,
            sort_num: self.sort_num,
        }
    }
}

impl<T> fmt::Debug for ColumnDef<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ColumnDef")
            .field("key", &self.key)
            .field("value", &self.value.map(|_| "<fn>"))
            .field("keyed_value", &self.keyed_value.map(|_| "<fn>"))
            .field("sort_key", &self.sort_key.map(|_| "<fn>"))
            .field("sort_num", &self.sort_num.map(|_| "<fn>"))
            .finish()
    }
}

/// Materialized page returned by a [`DataSource`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultSet<T> {
    /// Rows on the clamped current page.
    pub rows: Vec<T>,
    /// Total rows matching the query before pagination.
    pub total: usize,
    /// Clamped zero-based page index within `0..page_count`.
    pub page: usize,
    /// Total page count (always at least 1).
    pub page_count: usize,
}

impl<T> ResultSet<T> {
    /// 1-based index of the first visible row (`0` when empty).
    pub fn from_index(&self, page_size: usize) -> usize {
        if self.total == 0 {
            0
        } else {
            self.page.saturating_mul(page_size.max(1)).saturating_add(1)
        }
    }

    /// 1-based index of the last visible row (`0` when empty).
    pub fn to_index(&self, page_size: usize) -> usize {
        self.page.saturating_mul(page_size.max(1)).saturating_add(self.rows.len()).min(self.total)
    }
}

/// Abstraction implemented by both in-memory ([`ClientSource`]) and backend ([`RemoteSource`]) sources.
pub trait DataSource<T> {
    /// Evaluates `model` and returns the corresponding [`ResultSet`].
    fn query(&self, model: &QueryModel) -> ResultSet<T>;
}

/// In-memory [`DataSource`] executing global search, single-column sort, and pagination.
pub struct ClientSource<T> {
    /// Full backing row collection.
    pub rows: Vec<T>,
    /// Column projection definitions.
    pub columns: Vec<ColumnDef<T>>,
    /// Optional global search text projection (`None` disables search filtering).
    pub search_text: Option<fn(&T) -> String>,
}

impl<T: Clone> ClientSource<T> {
    /// Creates an in-memory data source with no search projection.
    pub fn new(rows: Vec<T>, columns: Vec<ColumnDef<T>>) -> Self {
        Self { rows, columns, search_text: None }
    }

    /// Attaches the global search text projection.
    #[must_use]
    pub fn searchable(mut self, f: fn(&T) -> String) -> Self {
        self.search_text = Some(f);
        self
    }
}

impl<T: Clone> DataSource<T> for ClientSource<T> {
    fn query(&self, model: &QueryModel) -> ResultSet<T> {
        let needle = model.search.trim();
        let mut idx: Vec<usize> = match self.search_text {
            Some(hay) if !needle.is_empty() => self
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| contains_ignore_case(&hay(r), needle))
                .map(|(i, _)| i)
                .collect(),
            _ => (0..self.rows.len()).collect(),
        };

        // Schwartzian transform over indices: extract each sort key once, keep ties stable
        // in both ascending and descending orders (matching `LocalProvider`), and clone only
        // the final page slice.
        if let Some(Sort { key, ascending }) = &model.sort
            && let Some(col) = self.columns.iter().find(|c| c.key.as_ref() == key.as_ref())
            && idx.len() > 1
            && col.has_projection()
        {
            let mut keyed: Vec<(usize, CellValue)> = idx
                .into_iter()
                .filter_map(|i| self.rows.get(i).map(|r| (i, col.project(r))))
                .collect();
            keyed.sort_by(|(_, ka), (_, kb)| {
                let ord = ka.cmp(kb);
                if *ascending { ord } else { ord.reverse() }
            });
            idx = keyed.into_iter().map(|(i, _)| i).collect();
        }

        let total = idx.len();
        let psize = model.page_size.max(1);
        let page_count = total.div_ceil(psize).max(1);
        let page = model.page.min(page_count.saturating_sub(1));
        let page_rows = idx
            .into_iter()
            .skip(page.saturating_mul(psize))
            .take(psize)
            .filter_map(|i| self.rows.get(i).cloned())
            .collect();

        ResultSet { rows: page_rows, total, page, page_count }
    }
}

/// Synchronous adapter wrapping a backend-fetched [`ResultSet`] closure.
///
/// ```
/// use adoreka_grid_core::{DataSource, QueryModel, RemoteSource, ResultSet};
///
/// let src = RemoteSource::new(|m: &QueryModel| ResultSet {
///     rows: vec!["server-row".to_string()],
///     total: 1,
///     page: m.page,
///     page_count: 1,
/// });
/// let page = src.query(&QueryModel::new(10).with_search("anything"));
/// assert_eq!(page.rows, ["server-row"]);
/// ```
pub struct RemoteSource<T, F: Fn(&QueryModel) -> ResultSet<T>> {
    fetch: F,
    _marker: PhantomData<fn() -> T>,
}

impl<T, F: Fn(&QueryModel) -> ResultSet<T>> RemoteSource<T, F> {
    /// Wraps `fetch` as a [`DataSource`].
    pub fn new(fetch: F) -> Self {
        Self { fetch, _marker: PhantomData }
    }
}

impl<T, F: Fn(&QueryModel) -> ResultSet<T>> DataSource<T> for RemoteSource<T, F> {
    fn query(&self, model: &QueryModel) -> ResultSet<T> {
        (self.fetch)(model)
    }
}
