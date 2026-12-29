//! Headless-first virtualized Data Grid for **Dioxus `0.8`**.
//!
//! Combines the pure-Rust [`adoreka_grid_core`] engine with:
//! - **21 compound RSX parts** ([`Root`], [`Toolbar`], [`Search`], [`ColumnFilter`],
//!   [`FilterChips`], [`ColumnChooser`], [`Viewport`], [`Table`], [`Header`], [`HeaderCell`],
//!   [`Body`], [`VirtualBody`], [`GroupHeader`], [`Row`], [`DetailRow`], [`Cell`],
//!   [`EditableCell`], [`Empty`], [`Footer`], [`TotalsRow`], [`Pagination`]) plus [`Spinner`].
//! - **`use_data_grid` controller hook** for 100% custom consumer-owned layouts.
//! - **Batteries-included [`DataGrid`] component** wired over those exact compound parts.
//! - **Zero `document::eval`** — all browser integrations use typed `wasm32` `web_sys` APIs.
//! - **100% pure headless** — zero bundled CSS; style emitted `data-slot` attributes freely.

#![forbid(unsafe_code)]

pub mod column;
pub mod context;
pub mod controller;
pub mod dom;
pub mod dynamic;
pub mod parts;
pub mod root;
pub mod styled;
pub mod virtualize;

pub use adoreka_grid_core;
pub use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, Combine, DYNAMIC_SEARCH_TEXT, DataProvider,
    DataSource, DynamicRow, ExportData, ExportFormat, Filter, FilterModel, FilterOp, GridDate,
    GridLayout, GridPage, GridQuery, GridState, Key, LocalProvider, MultiSort, QueryModel,
    ResultSet, Sort, ViewMode, dynamic_cell_value, dynamic_column_def, dynamic_search_text,
};
pub use column::{
    CellRenderFn, GridAlign, GridColumn, GridDensity, KeyedCellRenderFn, KeyedTextFn, KeyedValueFn,
    SortKeyFn, SortNumFn,
};
pub use context::{
    DataGridContext, DataGridRowsContext, use_data_grid_context, use_data_grid_rows,
};
pub use controller::{DataGridController, HeadlessGridConfig, use_data_grid};
pub use dom::{data_flag, download_bytes, download_csv, encode_csv, load_layout, save_layout};
pub use dynamic::{DYNAMIC_ROW_ID, dynamic_cell_render, dynamic_cell_text, dynamic_row_id};
pub use parts::{
    Body, BodyProps, Cell, CellProps, ColumnChooser, ColumnChooserProps, ColumnFilter,
    ColumnFilterProps, DetailRow, DetailRowProps, EditableCell, EditableCellProps, Empty,
    EmptyProps, FilterChips, FilterChipsProps, Footer, FooterProps, GroupHeader, GroupHeaderProps,
    Header, HeaderCell, HeaderCellProps, HeaderProps, Pagination, PaginationProps, Row, RowProps,
    Search, SearchProps, Spinner, SpinnerProps, Table, TableProps, Toolbar, ToolbarProps,
    TotalsRow, TotalsRowProps, Viewport, ViewportProps, VirtualBody, VirtualBodyProps,
};
pub use root::{Root, RootProps};
pub use styled::{DataGrid, DataGridProps};
pub use virtualize::virtual_window;

/// Non-colliding prelude re-exporting high-level Data Grid types, hooks, and helpers.
///
/// Bare `Root` is intentionally excluded so `adoreka_kit::prelude::*` stays unambiguous
/// across pillars; import compound parts via `adoreka_grid::*` or `adoreka_kit::data_grid::*`.
pub mod prelude {
    pub use adoreka_grid_core::{
        AggValue, Aggregate, CellValue, ColumnDef, Combine, DYNAMIC_SEARCH_TEXT, DataProvider,
        DataSource, DynamicRow, ExportData, ExportFormat, Filter, FilterModel, FilterOp, GridDate,
        GridLayout, GridPage, GridQuery, GridState, Key, LocalProvider, MultiSort, QueryModel,
        ResultSet, Sort, ViewMode, dynamic_cell_value, dynamic_column_def, dynamic_search_text,
    };

    pub use crate::column::{GridAlign, GridColumn, GridDensity};
    pub use crate::context::{
        DataGridContext, DataGridRowsContext, use_data_grid_context, use_data_grid_rows,
    };
    pub use crate::controller::{DataGridController, HeadlessGridConfig, use_data_grid};
    pub use crate::dom::{download_csv, encode_csv, load_layout, save_layout};
    pub use crate::dynamic::{
        DYNAMIC_ROW_ID, dynamic_cell_render, dynamic_cell_text, dynamic_row_id,
    };
    pub use crate::parts::Spinner;
    pub use crate::styled::{DataGrid, DataGridProps};
    pub use crate::virtualize::virtual_window;
}
