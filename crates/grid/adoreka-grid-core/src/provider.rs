//! Unified index-based [`DataProvider`] abstraction for local and remote datasets.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

use crate::filter::{Combine, CompiledFilter, FilterModel};
use crate::pipeline::{AggValue, Aggregate, MultiSort, fold_nums};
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

/// Grouped projection of filtered row indices plus per-group aggregates.
#[derive(Clone, Debug, PartialEq)]
pub struct RowGroup {
    /// Formatted group key label.
    pub key: String,
    /// Ordered backing row indices belonging to this group.
    pub indices: Vec<usize>,
    /// Computed `(column_key, AggValue)` summaries for this group.
    pub aggregates: Vec<(String, AggValue)>,
}

/// Faceted value frequency and numeric range summary for one column.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FacetedSummary {
    /// Unique stringified cell values paired with occurrence counts, sorted descending by count.
    pub unique_values: Vec<(String, usize)>,
    /// Minimum finite numeric value observed, if any.
    pub min: Option<f64>,
    /// Maximum finite numeric value observed, if any.
    pub max: Option<f64>,
}

/// Synchronous data-provider seam driving a grid renderer from a [`GridQuery`].
pub trait DataProvider<T> {
    /// Evaluates `query` and returns the resulting [`GridPage`].
    fn query(&self, query: &GridQuery) -> GridPage<T>;
}

/// Index-based in-memory provider over a shared [`Rc<[T]>`] dataset.
///
/// Filtering uses pre-compiled predicates, sorting uses O(N) Schwartzian key extraction,
/// and aggregation uses zero-allocation streaming folds.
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
    /// Sort keys are extracted exactly once per row (O(N) Schwartzian transform).
    pub fn filtered_indices(&self, query: &GridQuery) -> Vec<usize> {
        let resolved_filters: Vec<(CompiledFilter, BorrowedProjection<'_, T>)> = query
            .filters
            .filters
            .iter()
            .filter_map(|f| self.project(&f.key).map(|p| (f.compile(), p)))
            .collect();

        let needle = query.search.trim();
        let mut idx: Vec<usize> = (0..self.rows.len())
            .filter(|&i| {
                self.rows
                    .get(i)
                    .is_some_and(|r| self.matches_row(r, needle, &query.filters, &resolved_filters))
            })
            .collect();

        if !query.sort.sorts.is_empty() && idx.len() > 1 {
            let keys: Vec<(BorrowedProjection<'_, T>, bool)> = query
                .sort
                .sorts
                .iter()
                .filter_map(|s: &Sort| self.project(s.key()).map(|p| (p, s.ascending)))
                .collect();
            if let [(proj, asc)] = keys.as_slice() {
                let mut keyed: Vec<(usize, CellValue)> = idx
                    .into_iter()
                    .filter_map(|i| self.rows.get(i).map(|r| (i, proj(r))))
                    .collect();
                keyed.sort_by(|(_, ka), (_, kb)| {
                    let ord = ka.cmp(kb);
                    if *asc { ord } else { ord.reverse() }
                });
                idx = keyed.into_iter().map(|(i, _)| i).collect();
            } else if !keys.is_empty() {
                let mut keyed: Vec<(usize, Vec<CellValue>)> = idx
                    .into_iter()
                    .filter_map(|i| {
                        self.rows.get(i).map(|r| (i, keys.iter().map(|(p, _)| p(r)).collect()))
                    })
                    .collect();
                keyed.sort_by(|(_, ka), (_, kb)| cmp_key_vecs(ka, kb, &keys));
                idx = keyed.into_iter().map(|(i, _)| i).collect();
            }
        }

        idx
    }

    /// Groups filtered/sorted row indices by `group_key` and computes per-group aggregates.
    pub fn grouped_indices(&self, query: &GridQuery, group_key: &str) -> Vec<RowGroup> {
        let idx = self.filtered_indices(query);
        let Some(proj) = self.project(group_key) else {
            return Vec::new();
        };
        let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
        let mut positions: HashMap<String, usize> = HashMap::new();
        for i in idx {
            let Some(row) = self.rows.get(i) else { continue };
            let label = cell_label(&proj(row));
            let key_norm = label.to_lowercase();
            if let Some(&pos) = positions.get(&key_norm) {
                if let Some((_, list)) = groups.get_mut(pos) {
                    list.push(i);
                }
            } else {
                let pos = groups.len();
                positions.insert(key_norm, pos);
                groups.push((label, vec![i]));
            }
        }
        groups
            .into_iter()
            .map(|(key, indices)| {
                let aggregates = query
                    .aggregates
                    .iter()
                    .map(|(ak, agg)| (ak.clone(), self.aggregate_indices(&indices, ak, *agg)))
                    .collect();
                RowGroup { key, indices, aggregates }
            })
            .collect()
    }

    /// Computes unique value counts and numeric min/max over `col_key` for the filtered set.
    pub fn faceted_summary(&self, query: &GridQuery, col_key: &str) -> FacetedSummary {
        let idx = self.filtered_indices(query);
        let Some(proj) = self.project(col_key) else {
            return FacetedSummary::default();
        };
        let mut counts: HashMap<String, usize> = HashMap::new();
        let mut min: Option<f64> = None;
        let mut max: Option<f64> = None;
        for i in idx {
            let Some(row) = self.rows.get(i) else { continue };
            let val = proj(row);
            if let Some(n) = val.as_f64().filter(|f| f.is_finite()) {
                min = Some(min.map_or(n, |cur| cur.min(n)));
                max = Some(max.map_or(n, |cur| cur.max(n)));
            }
            *counts.entry(cell_label(&val)).or_insert(0) += 1;
        }
        let mut unique_values: Vec<(String, usize)> = counts.into_iter().collect();
        unique_values.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        FacetedSummary { unique_values, min, max }
    }

    /// Computes footer aggregates over an already-computed index slice.
    pub fn aggregates_for_indices(
        &self,
        idx: &[usize],
        reqs: &[(String, Aggregate)],
    ) -> Vec<(String, AggValue)> {
        reqs.iter()
            .map(|(key, agg)| (key.clone(), self.aggregate_indices(idx, key, *agg)))
            .collect()
    }

    fn matches_row(
        &self,
        row: &T,
        needle: &str,
        filter_model: &FilterModel,
        resolved: &[(CompiledFilter, BorrowedProjection<'_, T>)],
    ) -> bool {
        if !needle.is_empty()
            && let Some(hay) = self.search_text
            && !contains_ignore_case(&hay(row), needle)
        {
            return false;
        }
        if resolved.is_empty() {
            return true;
        }
        match filter_model.combine {
            Combine::All => resolved.iter().all(|(f, p)| f.matches_value(&p(row))),
            Combine::Any => resolved.iter().any(|(f, p)| f.matches_value(&p(row))),
        }
    }

    fn project(&self, key: &str) -> Option<BorrowedProjection<'_, T>> {
        let col = self.columns.iter().find(|c| c.key.as_ref() == key)?;
        if let Some(v) = col.value {
            Some(Box::new(move |r: &T| v(r)))
        } else if let Some(kv) = col.keyed_value {
            let col_key = col.key.as_ref();
            Some(Box::new(move |r: &T| kv(r, col_key)))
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
        fold_nums(idx.iter().filter_map(|&i| self.rows.get(i).and_then(|r| proj(r).as_f64())), agg)
    }
}

fn cmp_key_vecs<T>(
    ka: &[CellValue],
    kb: &[CellValue],
    keys: &[(BorrowedProjection<'_, T>, bool)],
) -> Ordering {
    for ((a, b), (_, ascending)) in ka.iter().zip(kb.iter()).zip(keys.iter()) {
        let ord = a.cmp(b);
        let ord = if *ascending { ord } else { ord.reverse() };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

fn cell_label(v: &CellValue) -> String {
    match v {
        CellValue::Empty => String::new(),
        CellValue::Text(s) => s.clone(),
        CellValue::Int(n) => n.to_string(),
        CellValue::Number(f) => f.to_string(),
        CellValue::Bool(b) => b.to_string(),
    }
}

impl<T: Clone + 'static> DataProvider<T> for LocalProvider<'_, T> {
    fn query(&self, query: &GridQuery) -> GridPage<T> {
        let idx = self.filtered_indices(query);
        let aggregates = self.aggregates_for_indices(&idx, &query.aggregates);
        let total = idx.len();
        let psize = query.page_size.max(1);
        let page_count = total.div_ceil(psize).max(1);
        let page = query.page.min(page_count.saturating_sub(1));
        let rows = idx
            .into_iter()
            .skip(page.saturating_mul(psize))
            .take(psize)
            .filter_map(|i| self.rows.get(i).cloned())
            .collect();
        GridPage { rows, total, page, page_count, aggregates }
    }
}
