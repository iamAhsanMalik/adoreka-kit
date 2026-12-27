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
//! - **Opt-in layered CSS** ([`STYLED_CSS`] behind `feature = "styled"`).

#![forbid(unsafe_code)]

pub mod column;
pub mod context;
pub mod controller;
pub mod dom;
pub mod parts;
pub mod root;
pub mod styled;
pub mod virtualize;

pub use adoreka_grid_core;
pub use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, Combine, DataProvider, DataSource, ExportData,
    ExportFormat, Filter, FilterModel, FilterOp, GridDate, GridLayout, GridPage, GridQuery,
    GridState, Key, LocalProvider, MultiSort, QueryModel, ResultSet, Sort, ViewMode,
};
pub use column::{CellRenderFn, GridAlign, GridColumn, GridDensity, SortKeyFn, SortNumFn};
pub use context::{
    DataGridContext, DataGridRowsContext, use_data_grid_context, use_data_grid_rows,
};
pub use controller::{DataGridController, HeadlessGridConfig, use_data_grid};
pub use dom::{data_flag, download_bytes, download_csv, encode_csv, load_layout, save_layout};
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

/// Opt-in Adoreka Design System stylesheet (`@layer adoreka.tokens, adoreka.components;`).
#[cfg(feature = "styled")]
pub const STYLED_CSS: &str = include_str!("../assets/adoreka-grid.css");

/// Non-colliding prelude re-exporting high-level Data Grid types, hooks, and helpers.
///
/// Bare `Root` is intentionally excluded so `adoreka_kit::prelude::*` stays unambiguous
/// across pillars; import compound parts via `adoreka_grid::*` or `adoreka_kit::data_grid::*`.
pub mod prelude {
    pub use adoreka_grid_core::{
        AggValue, Aggregate, CellValue, ColumnDef, Combine, DataProvider, DataSource, ExportData,
        ExportFormat, Filter, FilterModel, FilterOp, GridDate, GridLayout, GridPage, GridQuery,
        GridState, Key, LocalProvider, MultiSort, QueryModel, ResultSet, Sort, ViewMode,
    };

    pub use crate::column::{GridAlign, GridColumn, GridDensity};
    pub use crate::context::{
        DataGridContext, DataGridRowsContext, use_data_grid_context, use_data_grid_rows,
    };
    pub use crate::controller::{DataGridController, HeadlessGridConfig, use_data_grid};
    pub use crate::dom::{download_csv, encode_csv, load_layout, save_layout};
    pub use crate::parts::Spinner;
    pub use crate::styled::{DataGrid, DataGridProps};
    pub use crate::virtualize::virtual_window;
}
