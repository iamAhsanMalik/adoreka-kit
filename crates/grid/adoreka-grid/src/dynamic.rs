//! Monomorphic [`DynamicRow`] helpers for sharing a single compiled `DataGrid<DynamicRow>`.

use adoreka_grid_core::{DynamicRow, Key, dynamic_cell_value};
use dioxus::prelude::*;

use crate::column::GridColumn;

/// Non-capturing row ID extractor for [`DynamicRow`].
pub fn dynamic_row_id(row: &DynamicRow) -> String {
    row.id().to_owned()
}

/// Coerced `fn` pointer constant for [`dynamic_row_id`] so RSX props need no `as` cast.
pub const DYNAMIC_ROW_ID: fn(&DynamicRow) -> String = dynamic_row_id;

/// Non-capturing keyed cell text formatter for [`DynamicRow`].
pub fn dynamic_cell_text(row: &DynamicRow, key: &str) -> String {
    row.text(key)
}

/// Non-capturing keyed cell renderer displaying `row.text(key)` for [`DynamicRow`].
pub fn dynamic_cell_render(row: &DynamicRow, key: &str) -> Element {
    let text = row.text(key);
    rsx! { "{text}" }
}

fn empty_cell_render(_row: &DynamicRow) -> Element {
    rsx! {}
}

impl GridColumn<DynamicRow> {
    /// Creates a dynamic column wired to [`dynamic_cell_value`] and [`dynamic_cell_render`].
    ///
    /// Combine with `.aggregate(...)`, `.editable_dynamic()`, `.align(...)`, `.width(...)`,
    /// or `.render_with(...)` while keeping every table on one `DataGrid<DynamicRow>` type.
    pub fn dynamic(key: impl Into<Key>, label: impl Into<Key>) -> Self {
        Self::new(key, label, empty_cell_render)
            .keyed_value(dynamic_cell_value)
            .keyed_render(dynamic_cell_render)
    }

    /// Enables inline cell editing seeded from [`dynamic_cell_text`].
    #[must_use]
    pub const fn editable_dynamic(self) -> Self {
        self.keyed_editable(dynamic_cell_text)
    }
}
