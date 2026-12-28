//! Column filter predicates, pre-compiled evaluators, and logical combinators.

use std::cmp::Ordering;

use crate::query::Key;
use crate::value::{
    CellValue, cmp_f64, cmp_i64_f64, cmp_ignore_case, contains_ignore_case, starts_with_ignore_case,
};

/// Tolerance used when comparing numeric cells against string-encoded numeric operands.
const NUM_STR_EPSILON: f64 = 1e-12;

/// Comparison operator used by [`Filter`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FilterOp {
    /// Exact match (case-insensitive for text; supports string operands against numeric/bool cells).
    Equals,
    /// Logical negation of [`FilterOp::Equals`].
    NotEquals,
    /// Case-insensitive substring match.
    Contains,
    /// Case-insensitive prefix match.
    StartsWith,
    /// Strictly greater than.
    GreaterThan,
    /// Greater than or equal to.
    GreaterOrEqual,
    /// Strictly less than.
    LessThan,
    /// Less than or equal to.
    LessOrEqual,
    /// Cell is [`CellValue::Empty`] or whitespace-only text.
    IsEmpty,
    /// Cell is non-empty.
    IsNotEmpty,
    /// Cell matches any value in [`Filter::values`] (or comma-separated [`Filter::value`] text).
    In,
}

impl FilterOp {
    /// Returns a concise human-readable label suitable for filter chips and menus.
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Equals => "=",
            Self::NotEquals => "≠",
            Self::Contains => "contains",
            Self::StartsWith => "starts with",
            Self::GreaterThan => ">",
            Self::GreaterOrEqual => "≥",
            Self::LessThan => "<",
            Self::LessOrEqual => "≤",
            Self::IsEmpty => "is empty",
            Self::IsNotEmpty => "is not empty",
            Self::In => "in",
        }
    }
}

/// Pre-parsed filter operand avoiding repeated `trim()` / `parse::<f64>()` per row.
#[derive(Clone, Debug)]
struct CompiledOperand {
    raw: CellValue,
    trimmed_text: Option<String>,
    num: Option<f64>,
    bool_val: Option<bool>,
}

impl CompiledOperand {
    fn from_value(value: &CellValue) -> Self {
        let (trimmed_text, num, bool_val) = match value {
            CellValue::Text(raw) => {
                let t = raw.trim();
                (Some(t.to_owned()), t.parse::<f64>().ok(), parse_bool_str(t))
            }
            _ => (None, None, None),
        };
        Self { raw: value.clone(), trimmed_text, num, bool_val }
    }

    fn has_nan(&self, cell: &CellValue) -> bool {
        matches!(cell, CellValue::Number(f) if f.is_nan())
            || matches!(self.raw, CellValue::Number(t) if t.is_nan())
            || self.num.is_some_and(f64::is_nan)
    }

    fn matches_eq(&self, cell: &CellValue) -> bool {
        if self.has_nan(cell) {
            return false;
        }
        let Some(target) = self.trimmed_text.as_deref() else {
            return cell == &self.raw;
        };
        match cell {
            CellValue::Empty => target.is_empty(),
            CellValue::Bool(b) => self.bool_val == Some(*b),
            CellValue::Int(n) => self.num.is_some_and(|t| cmp_i64_f64(*n, t) == Ordering::Equal),
            CellValue::Number(f) => self.num.is_some_and(|t| (*f - t).abs() <= NUM_STR_EPSILON),
            CellValue::Text(s) => cmp_ignore_case(s.trim(), target) == Ordering::Equal,
        }
    }

    fn cmp_cell(&self, cell: &CellValue) -> Option<Ordering> {
        if self.has_nan(cell) || matches!(cell, CellValue::Empty) {
            return None;
        }
        let Some(target) = self.trimmed_text.as_deref() else {
            return Some(cell.cmp(&self.raw));
        };
        match cell {
            CellValue::Int(n) => self.num.map(|t| cmp_i64_f64(*n, t)),
            CellValue::Number(f) => self.num.map(|t| cmp_f64(*f, t)),
            CellValue::Text(s) => Some(cmp_ignore_case(s.trim(), target)),
            CellValue::Bool(b) => self.bool_val.map(|t| b.cmp(&t)),
            CellValue::Empty => None,
        }
    }

    fn matches_text(&self, cell: &CellValue, pred: fn(&str, &str) -> bool) -> bool {
        let Some(needle) = self.trimmed_text.as_deref() else { return false };
        if needle.is_empty() {
            return true;
        }
        match cell {
            CellValue::Text(s) => pred(s, needle),
            CellValue::Int(n) => pred(&n.to_string(), needle),
            CellValue::Number(f) => pred(&f.to_string(), needle),
            CellValue::Bool(b) => pred(if *b { "true" } else { "false" }, needle),
            CellValue::Empty => false,
        }
    }
}

/// A compiled [`Filter`] ready for high-throughput row scanning with zero per-row parsing.
#[derive(Clone, Debug)]
pub struct CompiledFilter {
    /// Target column key.
    pub key: Key,
    op: FilterOp,
    operand: CompiledOperand,
    in_operands: Vec<CompiledOperand>,
}

impl CompiledFilter {
    /// Evaluates this pre-compiled predicate against a projected [`CellValue`].
    #[must_use]
    pub fn matches_value(&self, cell: &CellValue) -> bool {
        match self.op {
            FilterOp::IsEmpty => cell.is_empty(),
            FilterOp::IsNotEmpty => !cell.is_empty(),
            FilterOp::Contains => self.operand.matches_text(cell, contains_ignore_case),
            FilterOp::StartsWith => self.operand.matches_text(cell, starts_with_ignore_case),
            FilterOp::Equals => self.operand.matches_eq(cell),
            FilterOp::NotEquals => !self.operand.matches_eq(cell),
            FilterOp::GreaterThan => self.operand.cmp_cell(cell) == Some(Ordering::Greater),
            FilterOp::GreaterOrEqual => {
                matches!(self.operand.cmp_cell(cell), Some(Ordering::Greater | Ordering::Equal))
            }
            FilterOp::LessThan => self.operand.cmp_cell(cell) == Some(Ordering::Less),
            FilterOp::LessOrEqual => {
                matches!(self.operand.cmp_cell(cell), Some(Ordering::Less | Ordering::Equal))
            }
            FilterOp::In => self.in_operands.iter().any(|op| op.matches_eq(cell)),
        }
    }
}

/// A single per-column filter predicate: `key <op> value` (or `key in values`).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Filter {
    /// Target column key.
    pub key: Key,
    /// Operator evaluated against projected cell values.
    pub op: FilterOp,
    /// Scalar operand (ignored by `IsEmpty`/`IsNotEmpty`; CSV fallback for `In`).
    pub value: CellValue,
    /// Set operands for [`FilterOp::In`].
    #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "Vec::is_empty"))]
    pub values: Vec<CellValue>,
}

impl Filter {
    /// Creates a new filter predicate for `key`, `op`, and `value`.
    pub fn new(key: impl Into<Key>, op: FilterOp, value: impl Into<CellValue>) -> Self {
        Self { key: key.into(), op, value: value.into(), values: Vec::new() }
    }

    /// Creates a multi-select set filter matching any element in `values`.
    pub fn one_of(key: impl Into<Key>, values: Vec<CellValue>) -> Self {
        Self { key: key.into(), op: FilterOp::In, value: CellValue::Empty, values }
    }

    /// Creates an equality filter (`key == value`).
    pub fn equals(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::Equals, value)
    }

    /// Creates an inequality filter (`key != value`).
    pub fn not_equals(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::NotEquals, value)
    }

    /// Creates a case-insensitive substring filter.
    pub fn contains(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::Contains, value)
    }

    /// Creates a case-insensitive prefix filter.
    pub fn starts_with(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::StartsWith, value)
    }

    /// Creates a strictly-greater-than filter (`key > value`).
    pub fn greater_than(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::GreaterThan, value)
    }

    /// Creates a greater-or-equal filter (`key >= value`).
    pub fn greater_or_equal(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::GreaterOrEqual, value)
    }

    /// Creates a strictly-less-than filter (`key < value`).
    pub fn less_than(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::LessThan, value)
    }

    /// Creates a less-or-equal filter (`key <= value`).
    pub fn less_or_equal(key: impl Into<Key>, value: impl Into<CellValue>) -> Self {
        Self::new(key, FilterOp::LessOrEqual, value)
    }

    /// Creates an emptiness filter matching [`CellValue::Empty`] or blank text.
    pub fn is_empty(key: impl Into<Key>) -> Self {
        Self::new(key, FilterOp::IsEmpty, CellValue::Empty)
    }

    /// Creates a non-empty filter.
    pub fn is_not_empty(key: impl Into<Key>) -> Self {
        Self::new(key, FilterOp::IsNotEmpty, CellValue::Empty)
    }

    /// Compiles this predicate once so repeated row evaluations avoid string/number parsing.
    #[must_use]
    pub fn compile(&self) -> CompiledFilter {
        let in_operands = if self.op != FilterOp::In {
            Vec::new()
        } else if !self.values.is_empty() {
            self.values.iter().map(CompiledOperand::from_value).collect()
        } else if let CellValue::Text(csv) = &self.value {
            csv.split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(|item| CompiledOperand::from_value(&CellValue::Text(item.to_owned())))
                .collect()
        } else {
            Vec::new()
        };
        CompiledFilter {
            key: self.key.clone(),
            op: self.op.clone(),
            operand: CompiledOperand::from_value(&self.value),
            in_operands,
        }
    }

    /// Evaluates this predicate against a projected [`CellValue`].
    #[must_use]
    pub fn matches_value(&self, cell: &CellValue) -> bool {
        self.compile().matches_value(cell)
    }
}

fn parse_bool_str(s: &str) -> Option<bool> {
    if s.eq_ignore_ascii_case("true") {
        Some(true)
    } else if s.eq_ignore_ascii_case("false") {
        Some(false)
    } else {
        None
    }
}

/// Logical mode controlling how filters in a [`FilterModel`] combine.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Combine {
    /// A row passes only when every filter matches (logical AND).
    #[default]
    All,
    /// A row passes when any filter matches (logical OR).
    Any,
}

/// A collection of per-column [`Filter`] predicates and their combination mode.
#[derive(Clone, Debug, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct FilterModel {
    /// Active column filter predicates.
    pub filters: Vec<Filter>,
    /// Combination mode (`All` by default).
    pub combine: Combine,
}

impl FilterModel {
    /// Creates an empty pass-through filter model.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a filter predicate.
    #[must_use]
    pub fn with(mut self, filter: Filter) -> Self {
        self.filters.push(filter);
        self
    }

    /// Switches combination semantics to logical OR ([`Combine::Any`]).
    #[must_use]
    pub fn any(mut self) -> Self {
        self.combine = Combine::Any;
        self
    }

    /// Returns `true` when no filters are active.
    pub fn is_empty(&self) -> bool {
        self.filters.is_empty()
    }
}
