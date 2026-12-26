//! Unified index-based [`DataProvider`] abstraction for local and remote datasets.

use std::cmp::Ordering;
use std::rc::Rc;

use crate::filter::{Combine, Filter, FilterModel};
use crate::pipeline::{AggValue, Aggregate, MultiSort, reduce_nums};
use crate::query::{ColumnDef, Sort};
use crate::value::{CellValue, contains_ignore_case};

type BorrowedProjection<'a, T> = Box<dyn Fn(&T) -> CellValue + 'a>;

/// Complete transport-agnostic query request sent to a [`DataProvider`].
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GridQuery {
    /// Global search query text.
    pub search: String,
    /// Per-column filter predicates.
    pub filters: FilterModel,
    /// Multi-column sort specification.
    pub sort: MultiSort,
    /// Zero-based page index.
    pub page: usize,
    /// Rows per page (clamped to at least 1).
    pub page_size: usize,
    /// Requested `(column_key, Aggregate)` footer summaries over the filtered set.
    pub aggregates: Vec<(String, Aggregate)>,
}

impl GridQuery {
    /// Creates a first-page query with no search, filters, sort, or aggregates.
    pub fn new(page_size: usize) -> Self {
        Self { page_size: page_size.max(1), ..Self::default() }
    }
}

/// One materialized page returned by a [`DataProvider`].
#[derive(Clone, Debug, PartialEq)]
pub struct GridPage<T> {
    /// Rows on the clamped current page (at most `page_size`).
    pub rows: Vec<T>,
    /// Total rows after search and filtering (before pagination).
    pub total: usize,
    /// Clamped zero-based page index within `0..page_count`.
    pub page: usize,
    /// Total number of pages (always at least 1).
    pub page_count: usize,
    /// Computed aggregates in the order requested.
    pub aggregates: Vec<(String, AggValue)>,
}

/// Synchronous data-provider seam driving a grid renderer from a [`GridQuery`].
pub trait DataProvider<T> {
    /// Evaluates `query` and returns the resulting [`GridPage`].
    fn query(&self, query: &GridQuery) -> GridPage<T>;
}

/// Index-based in-memory provider over a shared [`Rc<[T]>`] dataset.
///
/// Only the visible page rows are cloned; filtering, sorting, and aggregation run
/// purely over row indices using hoisted column projections.
pub struct LocalProvider<'c, T> {
    rows: Rc<[T]>,
    columns: &'c [ColumnDef<T>],
    search_text: Option<fn(&T) -> String>,
}

impl<'c, T: Clone + 'static> LocalProvider<'c, T> {
    /// Creates a provider borrowing column metadata and sharing `rows`.
    pub fn new(rows: Rc<[T]>, columns: &'c [ColumnDef<T>]) -> Self {
        Self { rows, columns, search_text: None }
    }

    /// Attaches a global search text projection.
    #[must_use]
    pub fn search(mut self, f: fn(&T) -> String) -> Self {
        self.search_text = Some(f);
        self
    }

    /// Attaches an optional global search text projection.
    #[must_use]
    pub fn search_opt(mut self, f: Option<fn(&T) -> String>) -> Self {
        self.search_text = f;
        self
    }

    /// Returns all row indices surviving search and column filters, ordered by `query.sort`.
    ///
    /// Useful for full-dataset CSV export without cloning unselected or off-page rows.
    pub fn filtered_indices(&self, query: &GridQuery) -> Vec<usize> {
        let resolved_filters: Vec<(&Filter, Option<BorrowedProjection<'_, T>>)> =
            query.filters.filters.iter().map(|f| (f, self.project(&f.key))).collect();

        let needle = query.search.trim();
        let mut idx: Vec<usize> = (0..self.rows.len())
            .filter(|&i| self.matches_row(&self.rows[i], needle, &query.filters, &resolved_filters))
            .collect();

        if !query.sort.sorts.is_empty() {
            let keys: Vec<(BorrowedProjection<'_, T>, bool)> = query
                .sort
                .sorts
                .iter()
                .filter_map(|s: &Sort| self.project(s.key()).map(|p| (p, s.ascending)))
                .collect();
            if !keys.is_empty() {
                idx.sort_by(|&a, &b| cmp_indices(&self.rows, a, b, &keys));
            }
        }

        idx
    }

    fn matches_row(
        &self,
        row: &T,
        needle: &str,
        filter_model: &FilterModel,
        resolved: &[(&Filter, Option<BorrowedProjection<'_, T>>)],
    ) -> bool {
        if !needle.is_empty()
            && let Some(hay) = self.search_text
            && !contains_ignore_case(&hay(row), needle)
        {
            return false;
        }
        let matches_one = |&(f, ref proj): &(&Filter, Option<BorrowedProjection<'_, T>>)| match proj
        {
            Some(p) => f.matches_value(&p(row)),
            None => true,
        };
        match filter_model.combine {
            Combine::All => resolved.iter().all(matches_one),
            Combine::Any => resolved.is_empty() || resolved.iter().any(matches_one),
        }
    }

    fn project(&self, key: &str) -> Option<BorrowedProjection<'_, T>> {
        let col = self.columns.iter().find(|c| c.key == key)?;
        if let Some(v) = col.value {
            Some(Box::new(move |r: &T| v(r)))
        } else if let Some(n) = col.sort_num {
            Some(Box::new(move |r: &T| CellValue::Number(n(r))))
        } else if let Some(s) = col.sort_key {
            Some(Box::new(move |r: &T| CellValue::Text(s(r))))
        } else {
            None
        }
    }

    fn aggregate_indices(&self, idx: &[usize], key: &str, agg: Aggregate) -> AggValue {
        if agg == Aggregate::Count {
            return AggValue::Count(idx.len());
        }
        let Some(proj) = self.project(key) else {
            return AggValue::Empty;
        };
        let nums: Vec<f64> = idx.iter().filter_map(|&i| proj(&self.rows[i]).as_f64()).collect();
        reduce_nums(&nums, agg)
    }
}

fn cmp_indices<T>(
    rows: &[T],
    a: usize,
    b: usize,
    keys: &[(BorrowedProjection<'_, T>, bool)],
) -> Ordering {
    for (proj, ascending) in keys {
        let ord = proj(&rows[a]).cmp(&proj(&rows[b]));
        let ord = if *ascending { ord } else { ord.reverse() };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

impl<T: Clone + 'static> DataProvider<T> for LocalProvider<'_, T> {
    fn query(&self, query: &GridQuery) -> GridPage<T> {
        let idx = self.filtered_indices(query);

        let aggregates = query
            .aggregates
            .iter()
            .map(|(key, agg)| (key.clone(), self.aggregate_indices(&idx, key, *agg)))
            .collect();

        let total = idx.len();
        let psize = query.page_size.max(1);
        let page_count = total.div_ceil(psize).max(1);
        let page = query.page.min(page_count - 1);
        let rows =
            idx.into_iter().skip(page * psize).take(psize).map(|i| self.rows[i].clone()).collect();

        GridPage { rows, total, page, page_count, aggregates }
    }
}
