//! Typed cell values and zero-allocation case-insensitive string helpers.

use std::cmp::Ordering;

/// A typed cell value used for sorting, filtering, and aggregation.
///
/// [`CellValue`] implements a **total order** so columns can be sorted directly:
/// - [`CellValue::Empty`] sorts first.
/// - Text compares case-insensitively with an ASCII byte fast path.
/// - `Int` and `Number` compare numerically across variants, with `NaN` sorting last
///   and `NaN == NaN` so `Eq` and `Ord` remain reflexive.
/// - Cross-variant precedence is `Empty < Bool < Int/Number < Text`.
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum CellValue {
    /// Absent or blank cell value.
    Empty,
    /// Boolean value (`false < true`).
    Bool(bool),
    /// Signed 64-bit integer value.
    Int(i64),
    /// Floating-point numeric value (`NaN` sorts last).
    Number(f64),
    /// UTF-8 text value compared case-insensitively.
    Text(String),
}

impl CellValue {
    /// Extracts a numeric `f64` from `Int` or non-`NaN` `Number` values.
    pub fn as_f64(&self) -> Option<f64> {
        match *self {
            // Explicit floating-point extraction API; callers needing exact integers match `Int`.
            #[allow(clippy::cast_precision_loss)]
            Self::Int(i) => Some(i as f64),
            Self::Number(n) if !n.is_nan() => Some(n),
            _ => None,
        }
    }

    /// Returns `true` when this cell is [`CellValue::Empty`] or whitespace-only text.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(s) => s.trim().is_empty(),
            _ => false,
        }
    }

    /// Formats this cell value as display text (`""` for [`CellValue::Empty`]).
    pub fn display_text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Text(s) => s.clone(),
            Self::Int(i) => i.to_string(),
            Self::Number(n) => n.to_string(),
            Self::Bool(b) => b.to_string(),
        }
    }

    /// Fixed precedence rank used when comparing incompatible variants.
    const fn rank(&self) -> u8 {
        match self {
            Self::Empty => 0,
            Self::Bool(_) => 1,
            Self::Int(_) | Self::Number(_) => 2,
            Self::Text(_) => 3,
        }
    }

    /// Total comparison across all variants without panicking on `NaN`.
    fn total_cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Empty, Self::Empty) => Ordering::Equal,
            (Self::Bool(a), Self::Bool(b)) => a.cmp(b),
            (Self::Int(a), Self::Int(b)) => a.cmp(b),
            (Self::Int(a), Self::Number(b)) => cmp_i64_f64(*a, *b),
            (Self::Number(a), Self::Int(b)) => cmp_i64_f64(*b, *a).reverse(),
            (Self::Number(a), Self::Number(b)) => cmp_f64(*a, *b),
            (Self::Text(a), Self::Text(b)) => cmp_ignore_case(a, b),
            _ => self.rank().cmp(&other.rank()),
        }
    }
}

/// Exact comparison between an `i64` and an `f64` without lossy `i64 as f64` rounding.
///
/// Treats `-0.0 == 0.0` and sorts `NaN` strictly greater than all integers (matching [`cmp_f64`]).
pub(crate) fn cmp_i64_f64(i: i64, f: f64) -> Ordering {
    const MIN_I64_F64: f64 = -9_223_372_036_854_775_808.0; // -2^63 (exact in f64)
    const MAX_I64_EXCL_F64: f64 = 9_223_372_036_854_775_808.0; // +2^63 (exact in f64)

    if f.is_nan() {
        return Ordering::Less;
    }
    if f < MIN_I64_F64 {
        return Ordering::Greater;
    }
    if f >= MAX_I64_EXCL_F64 {
        return Ordering::Less;
    }
    // Range guards above ensure finite `f` is strictly in `[-2^63, 2^63)`, fitting in `i64`.
    #[allow(clippy::cast_possible_truncation)]
    let trunc = f.trunc() as i64;
    match i.cmp(&trunc) {
        Ordering::Equal => {
            let frac = f.fract();
            if frac > 0.0 {
                Ordering::Less
            } else if frac < 0.0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }
        ord => ord,
    }
}

/// Total floating-point comparison treating `-0.0 == 0.0` and `NaN` as equal to `NaN`
/// and greater than all finite/infinite numbers.
pub(crate) fn cmp_f64(a: f64, b: f64) -> Ordering {
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let a_norm = if a == 0.0 { 0.0 } else { a };
            let b_norm = if b == 0.0 { 0.0 } else { b };
            a_norm.total_cmp(&b_norm)
        }
    }
}

/// Zero-allocation case-insensitive comparison with an ASCII fast path.
pub fn cmp_ignore_case(a: &str, b: &str) -> Ordering {
    if a.is_ascii() && b.is_ascii() {
        for (&ab, &bb) in a.as_bytes().iter().zip(b.as_bytes()) {
            let ord = ab.to_ascii_lowercase().cmp(&bb.to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
        }
        return a.len().cmp(&b.len());
    }
    let mut a_chars = a.chars().flat_map(char::to_lowercase);
    let mut b_chars = b.chars().flat_map(char::to_lowercase);
    loop {
        match (a_chars.next(), b_chars.next()) {
            (Some(ac), Some(bc)) => {
                let ord = ac.cmp(&bc);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
        }
    }
}

/// Case-insensitive substring check with an allocation-free ASCII fast path.
pub fn contains_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if haystack.is_ascii() && needle.is_ascii() {
        let h = haystack.as_bytes();
        let n = needle.as_bytes();
        if n.len() > h.len() {
            return false;
        }
        return h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n));
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// Case-insensitive prefix check with an allocation-free ASCII fast path.
pub fn starts_with_ignore_case(haystack: &str, prefix: &str) -> bool {
    if prefix.is_empty() {
        return true;
    }
    if haystack.is_ascii() && prefix.is_ascii() {
        let h = haystack.as_bytes();
        let p = prefix.as_bytes();
        return h.len() >= p.len() && h[..p.len()].eq_ignore_ascii_case(p);
    }
    let mut h_chars = haystack.chars().flat_map(char::to_lowercase);
    for pc in prefix.chars().flat_map(char::to_lowercase) {
        if h_chars.next() != Some(pc) {
            return false;
        }
    }
    true
}

impl PartialEq for CellValue {
    fn eq(&self, other: &Self) -> bool {
        self.total_cmp(other) == Ordering::Equal
    }
}

impl Eq for CellValue {}

impl PartialOrd for CellValue {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CellValue {
    fn cmp(&self, other: &Self) -> Ordering {
        self.total_cmp(other)
    }
}

impl From<&str> for CellValue {
    fn from(s: &str) -> Self {
        Self::Text(s.to_string())
    }
}

impl From<String> for CellValue {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<i64> for CellValue {
    fn from(i: i64) -> Self {
        Self::Int(i)
    }
}

impl From<f64> for CellValue {
    fn from(n: f64) -> Self {
        Self::Number(n)
    }
}

impl From<bool> for CellValue {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}
