//! Monomorphic row representation for sharing one compiled grid instantiation across tables.

use std::sync::Arc;

use crate::query::{ColumnDef, Key};
use crate::value::CellValue;

/// Key-value row type backed by an immutable `Arc<[(Key, CellValue)]>`.
///
/// Using `DynamicRow` lets applications with dozens of admin or report tables
/// share a **single monomorphization** of `LocalProvider<DynamicRow>`,
/// `ClientSource<DynamicRow>`, and `DataGrid<DynamicRow>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicRow {
    id: String,
    cells: Arc<[(Key, CellValue)]>,
}

impl DynamicRow {
    /// Creates a new dynamic row from a stable row ID and `(column_key, CellValue)` pairs.
    pub fn new(
        id: impl Into<String>,
        cells: impl IntoIterator<Item = (impl Into<Key>, CellValue)>,
    ) -> Self {
        let collected: Vec<(Key, CellValue)> =
            cells.into_iter().map(|(k, v)| (k.into(), v)).collect();
        Self { id: id.into(), cells: Arc::from(collected) }
    }

    /// Returns the stable row identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns all `(key, value)` cells in insertion order.
    pub fn cells(&self) -> &[(Key, CellValue)] {
        &self.cells
    }

    /// Looks up a cell by column key.
    pub fn get(&self, key: &str) -> Option<&CellValue> {
        self.cells.iter().find(|(k, _)| k.as_ref() == key).map(|(_, v)| v)
    }

    /// Returns the cell value for `key`, defaulting to [`CellValue::Empty`] when absent.
    pub fn value(&self, key: &str) -> CellValue {
        self.get(key).cloned().unwrap_or(CellValue::Empty)
    }

    /// Formats the cell value for `key` as display text (`""` when empty or absent).
    pub fn text(&self, key: &str) -> String {
        self.get(key).map_or_else(String::new, format_cell_value)
    }

    /// Extracts a numeric `f64` value for `key` when present and numeric.
    pub fn as_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(CellValue::as_f64)
    }

    /// Joins all non-empty formatted cell values with single spaces for global search.
    pub fn search_string(&self) -> String {
        let mut out = String::new();
        for (_, value) in self.cells.iter() {
            if value.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            push_cell_value(&mut out, value);
        }
        out
    }
}

fn push_cell_value(out: &mut String, value: &CellValue) {
    use std::fmt::Write;
    match value {
        CellValue::Empty => {}
        CellValue::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        CellValue::Int(i) => {
            let _ = write!(out, "{i}");
        }
        CellValue::Number(n) => {
            let _ = write!(out, "{n}");
        }
        CellValue::Text(s) => out.push_str(s),
    }
}

fn format_cell_value(value: &CellValue) -> String {
    match value {
        CellValue::Empty => String::new(),
        CellValue::Text(s) => s.clone(),
        CellValue::Int(i) => i.to_string(),
        CellValue::Number(n) => n.to_string(),
        CellValue::Bool(b) => b.to_string(),
    }
}

/// Non-capturing keyed projection extracting `row.value(key)` for [`DynamicRow`].
pub fn dynamic_cell_value(row: &DynamicRow, key: &str) -> CellValue {
    row.value(key)
}

/// Non-capturing global search text extractor joining all non-empty cells of a [`DynamicRow`].
pub fn dynamic_search_text(row: &DynamicRow) -> String {
    row.search_string()
}

/// Builds a [`ColumnDef<DynamicRow>`] backed by [`dynamic_cell_value`].
pub fn dynamic_column_def(key: impl Into<Key>) -> ColumnDef<DynamicRow> {
    ColumnDef::new(key).keyed(dynamic_cell_value)
}

#[cfg(feature = "serde")]
impl serde::Serialize for DynamicRow {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        #[derive(serde::Serialize)]
        struct DynamicRowRef<'a> {
            id: &'a str,
            cells: &'a [(Key, CellValue)],
        }
        DynamicRowRef { id: &self.id, cells: &self.cells }.serialize(serializer)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for DynamicRow {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct DynamicRowOwned {
            id: String,
            cells: Vec<(String, CellValue)>,
        }
        let owned = DynamicRowOwned::deserialize(deserializer)?;
        Ok(Self::new(owned.id, owned.cells))
    }
}
