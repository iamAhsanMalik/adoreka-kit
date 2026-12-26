//! Column filter predicates and logical combinators.

use std::cmp::Ordering;

use crate::query::Key;
use crate::value::{
    CellValue, cmp_f64, cmp_ignore_case, contains_ignore_case, starts_with_ignore_case,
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

    /// Evaluates this predicate against a projected [`CellValue`].
    pub fn matches_value(&self, cell: &CellValue) -> bool {
        match self.op {
            FilterOp::IsEmpty => cell.is_empty(),
            FilterOp::IsNotEmpty => !cell.is_empty(),
            FilterOp::Contains => matches_text_op(cell, &self.value, contains_ignore_case),
            FilterOp::StartsWith => matches_text_op(cell, &self.value, starts_with_ignore_case),
            FilterOp::Equals => cell_matches_operand(cell, &self.value),
            FilterOp::NotEquals => !cell_matches_operand(cell, &self.value),
            FilterOp::GreaterThan => cmp_cell_operand(cell, &self.value) == Some(Ordering::Greater),
            FilterOp::GreaterOrEqual => {
                matches!(
                    cmp_cell_operand(cell, &self.value),
                    Some(Ordering::Greater | Ordering::Equal)
                )
            }
            FilterOp::LessThan => cmp_cell_operand(cell, &self.value) == Some(Ordering::Less),
            FilterOp::LessOrEqual => {
                matches!(
                    cmp_cell_operand(cell, &self.value),
                    Some(Ordering::Less | Ordering::Equal)
                )
            }
            FilterOp::In => self.matches_in(cell),
        }
    }

    fn matches_in(&self, cell: &CellValue) -> bool {
        if !self.values.is_empty() {
            return self.values.iter().any(|v| cell_matches_operand(cell, v));
        }
        if let CellValue::Text(csv) = &self.value {
            return csv
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .any(|item| cell_equals_str(cell, item));
        }
        false
    }
}

/// Evaluates `Contains` or `StartsWith` against text, numeric, or boolean cells.
fn matches_text_op(cell: &CellValue, operand: &CellValue, pred: fn(&str, &str) -> bool) -> bool {
    let CellValue::Text(raw_needle) = operand else {
        return false;
    };
    let needle = raw_needle.trim();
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

/// Compares `cell` for equality against `operand`, coercing string operands for numeric/bool cells.
fn cell_matches_operand(cell: &CellValue, operand: &CellValue) -> bool {
    if let CellValue::Text(raw) = operand {
        return cell_equals_str(cell, raw.trim());
    }
    cell == operand
}

/// Compares `cell` against a trimmed string operand.
fn cell_equals_str(cell: &CellValue, target: &str) -> bool {
    match cell {
        CellValue::Empty => target.is_empty(),
        CellValue::Bool(b) => {
            (target.eq_ignore_ascii_case("true") && *b)
                || (target.eq_ignore_ascii_case("false") && !*b)
        }
        CellValue::Int(n) => {
            target.parse::<f64>().is_ok_and(|t| (*n as f64 - t).abs() <= NUM_STR_EPSILON)
        }
        CellValue::Number(f) => {
            target.parse::<f64>().is_ok_and(|t| (*f - t).abs() <= NUM_STR_EPSILON)
        }
        CellValue::Text(s) => cmp_ignore_case(s.trim(), target) == Ordering::Equal,
    }
}

/// Compares ordering between `cell` and `operand`, supporting string-encoded numeric/bool inputs.
fn cmp_cell_operand(cell: &CellValue, operand: &CellValue) -> Option<Ordering> {
    if let CellValue::Text(raw) = operand {
        let target = raw.trim();
        return match cell {
            CellValue::Int(n) => target.parse::<f64>().ok().map(|t| cmp_f64(*n as f64, t)),
            CellValue::Number(f) => target.parse::<f64>().ok().map(|t| cmp_f64(*f, t)),
            CellValue::Text(s) => Some(cmp_ignore_case(s.trim(), target)),
            CellValue::Bool(b) => parse_bool_str(target).map(|t| b.cmp(&t)),
            CellValue::Empty => None,
        };
    }
    Some(cell.cmp(operand))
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
