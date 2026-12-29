//! Composable query-pipeline stages, multi-column sorting, and footer aggregation.

use std::cmp::Ordering;

use crate::filter::{Combine, CompiledFilter, FilterModel};
use crate::query::{ColumnDef, QueryModel, ResultSet, Sort};
use crate::value::{CellValue, contains_ignore_case};

/// A boxed row-to-[`CellValue`] projection function.
pub type Projection<T> = Box<dyn Fn(&T) -> CellValue>;

/// One composable stage of the grid row pipeline.
pub trait QueryStage<T> {
    /// Transforms `rows` using column projections from `columns`.
    fn apply(&self, rows: Vec<T>, columns: &[ColumnDef<T>]) -> Vec<T>;
}

/// Resolves a column's projection closure by key (`value` → `keyed_value` → `sort_num` → `sort_key`).
pub(crate) fn project_column<T: 'static>(
    columns: &[ColumnDef<T>],
    key: &str,
) -> Option<Projection<T>> {
    let col = columns.iter().find(|c| c.key.as_ref() == key)?;
    if let Some(v) = col.value {
        Some(Box::new(move |r: &T| v(r)))
    } else if let Some(kv) = col.keyed_value {
        let col_key = col.key.clone();
        Some(Box::new(move |r: &T| kv(r, col_key.as_ref())))
    } else if let Some(n) = col.sort_num {
        Some(Box::new(move |r: &T| CellValue::Number(n(r))))
    } else if let Some(s) = col.sort_key {
        Some(Box::new(move |r: &T| CellValue::Text(s(r))))
    } else {
        None
    }
}

/// [`QueryStage`] that applies a [`FilterModel`].
pub struct FilterStage<'a> {
    /// Filter configuration to evaluate.
    pub model: &'a FilterModel,
}

impl<'a> FilterStage<'a> {
    /// Creates a new filter stage referencing `model`.
    pub const fn new(model: &'a FilterModel) -> Self {
        Self { model }
    }
}

impl<T: 'static> QueryStage<T> for FilterStage<'_> {
    fn apply(&self, rows: Vec<T>, columns: &[ColumnDef<T>]) -> Vec<T> {
        if self.model.is_empty() {
            return rows;
        }
        let active: Vec<(Projection<T>, CompiledFilter)> = self
            .model
            .filters
            .iter()
            .filter_map(|f| project_column(columns, &f.key).map(|p| (p, f.compile())))
            .collect();
        if active.is_empty() {
            return rows;
        }
        rows.into_iter()
            .filter(|row| match self.model.combine {
                Combine::All => active.iter().all(|(p, f)| f.matches_value(&p(row))),
                Combine::Any => active.iter().any(|(p, f)| f.matches_value(&p(row))),
            })
            .collect()
    }
}

/// Ordered multi-column sort specification (first entry is primary).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MultiSort {
    /// Priority-ordered sort clauses.
    pub sorts: Vec<Sort>,
}

impl MultiSort {
    /// Creates an empty multi-column sort specification.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a tie-breaker sort clause.
    #[must_use]
    pub fn then(mut self, sort: Sort) -> Self {
        self.sorts.push(sort);
        self
    }

    /// Returns `true` when no sort clauses are active.
    pub fn is_empty(&self) -> bool {
        self.sorts.is_empty()
    }
}

/// [`QueryStage`] that applies a [`MultiSort`].
pub struct MultiSortStage<'a> {
    /// Multi-sort configuration to evaluate.
    pub model: &'a MultiSort,
}

impl<'a> MultiSortStage<'a> {
    /// Creates a new multi-sort stage referencing `model`.
    pub const fn new(model: &'a MultiSort) -> Self {
        Self { model }
    }
}

impl<T: 'static> QueryStage<T> for MultiSortStage<'_> {
    fn apply(&self, rows: Vec<T>, columns: &[ColumnDef<T>]) -> Vec<T> {
        if self.model.is_empty() || rows.len() <= 1 {
            return rows;
        }
        let keys: Vec<(Projection<T>, bool)> = self
            .model
            .sorts
            .iter()
            .filter_map(|s| project_column(columns, s.key()).map(|p| (p, s.ascending)))
            .collect();
        if keys.is_empty() {
            return rows;
        }
        // Schwartzian transform: extract sort keys exactly once per row (O(N)).
        let mut keyed: Vec<(Vec<CellValue>, T)> = rows
            .into_iter()
            .map(|row| (keys.iter().map(|(p, _)| p(&row)).collect(), row))
            .collect();
        keyed.sort_by(|(ka, _), (kb, _)| {
            for ((a, b), (_, ascending)) in ka.iter().zip(kb.iter()).zip(keys.iter()) {
                let ord = a.cmp(b);
                let ord = if *ascending { ord } else { ord.reverse() };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            Ordering::Equal
        });
        keyed.into_iter().map(|(_, row)| row).collect()
    }
}

/// Footer summary operation computed over the filtered row set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Aggregate {
    /// Sum of numeric values.
    Sum,
    /// Arithmetic mean of numeric values.
    Avg,
    /// Minimum numeric value.
    Min,
    /// Maximum numeric value.
    Max,
    /// Count of rows.
    Count,
}

/// Result produced by an [`Aggregate`] calculation.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum AggValue {
    /// Numeric result (`Sum`, `Avg`, `Min`, `Max`).
    Num(f64),
    /// Row count (`Count`).
    Count(usize),
    /// No numeric values were available to aggregate.
    Empty,
}

impl AggValue {
    /// Formats the aggregate cleanly for display in a table footer.
    pub fn display(&self) -> String {
        match *self {
            Self::Count(n) => n.to_string(),
            Self::Num(f) => {
                if !f.is_finite() {
                    "—".to_string()
                } else if (f - f.round()).abs() < 1e-9 && f.abs() <= 9_007_199_254_740_992.0 {
                    // Range guard above clamps `|f| <= 2^53`, so `f.round()` fits losslessly in `i64`.
                    #[allow(clippy::cast_possible_truncation)]
                    let int_val = f.round() as i64;
                    format!("{int_val}")
                } else {
                    format!("{f:.2}")
                }
            }
            Self::Empty => "—".to_string(),
        }
    }
}

/// Computes `agg` over column `key` across `rows` without heap-allocating a numeric buffer.
pub fn aggregate<T: 'static>(
    rows: &[T],
    columns: &[ColumnDef<T>],
    key: &str,
    agg: Aggregate,
) -> AggValue {
    if agg == Aggregate::Count {
        return AggValue::Count(rows.len());
    }
    let Some(proj) = project_column(columns, key) else {
        return AggValue::Empty;
    };
    fold_nums(rows.iter().filter_map(|r| proj(r).as_f64()), agg)
}

/// Zero-allocation streaming numeric fold for aggregate operations.
pub(crate) fn fold_nums(iter: impl Iterator<Item = f64>, agg: Aggregate) -> AggValue {
    let mut count = 0usize;
    let mut sum = 0.0_f64;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for val in iter {
        count = count.saturating_add(1);
        sum += val;
        if val < min {
            min = val;
        }
        if val > max {
            max = val;
        }
    }
    if count == 0 {
        return AggValue::Empty;
    }
    match agg {
        Aggregate::Sum => AggValue::Num(sum),
        // Row counts in UI tables are well within `f64`'s 52-bit exact integer mantissa.
        #[allow(clippy::cast_precision_loss)]
        Aggregate::Avg => AggValue::Num(sum / count as f64),
        Aggregate::Min => AggValue::Num(min),
        Aggregate::Max => AggValue::Num(max),
        Aggregate::Count => AggValue::Count(count),
    }
}

/// Composes global search, ordered [`QueryStage`]s, and pagination into a [`ResultSet`].
pub struct Pipeline<'c, T> {
    rows: Vec<T>,
    columns: &'c [ColumnDef<T>],
    search_text: Option<fn(&T) -> String>,
    stages: Vec<Box<dyn QueryStage<T> + 'c>>,
}

impl<'c, T: Clone + 'static> Pipeline<'c, T> {
    /// Starts a pipeline over `rows` and `columns`.
    pub fn new(rows: Vec<T>, columns: &'c [ColumnDef<T>]) -> Self {
        Self { rows, columns, search_text: None, stages: Vec::new() }
    }

    /// Attaches a global search projection function.
    #[must_use]
    pub fn search(mut self, f: fn(&T) -> String) -> Self {
        self.search_text = Some(f);
        self
    }

    /// Attaches an optional global search projection function.
    #[must_use]
    pub fn search_opt(mut self, f: Option<fn(&T) -> String>) -> Self {
        self.search_text = f;
        self
    }

    /// Appends a [`QueryStage`] to execute after global search.
    #[must_use]
    pub fn stage(mut self, stage: impl QueryStage<T> + 'c) -> Self {
        self.stages.push(Box::new(stage));
        self
    }

    /// Runs global search and all stages, returning every matching row before pagination.
    pub fn filtered(self, model: &QueryModel) -> Vec<T> {
        let needle = model.search.trim();
        let mut rows = match self.search_text {
            Some(hay) if !needle.is_empty() => {
                self.rows.into_iter().filter(|r| contains_ignore_case(&hay(r), needle)).collect()
            }
            _ => self.rows,
        };
        for stage in &self.stages {
            rows = stage.apply(rows, self.columns);
        }
        rows
    }

    /// Runs global search, all stages, and pagination for `model`.
    pub fn run(self, model: &QueryModel) -> ResultSet<T> {
        let rows = self.filtered(model);
        paginate(rows, model)
    }
}

/// Slices a filtered row vector into the page described by `model`.
pub fn paginate<T>(rows: Vec<T>, model: &QueryModel) -> ResultSet<T> {
    let total = rows.len();
    let psize = model.page_size.max(1);
    let page_count = total.div_ceil(psize).max(1);
    let page = model.page.min(page_count.saturating_sub(1));
    let page_rows = rows.into_iter().skip(page.saturating_mul(psize)).take(psize).collect();
    ResultSet { rows: page_rows, total, page, page_count }
}
