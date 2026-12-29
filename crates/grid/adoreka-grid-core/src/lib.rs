//! Headless, framework-agnostic data grid engine for Dioxus `0.8` and Rust.
//!
//! This crate consolidates the pure-Rust data pipeline, interaction controller,
//! composable query-stage plugins, column layout snapshots, RFC 4180 CSV export,
//! and proleptic Gregorian calendar math with **zero mandatory dependencies**.
//!
//! ```
//! use adoreka_grid_core::{
//!     CellValue, ClientSource, ColumnDef, DataSource, QueryModel, Sort,
//! };
//!
//! #[derive(Clone)]
//! struct Member {
//!     name: &'static str,
//!     score: f64,
//! }
//!
//! let rows = vec![
//!     Member { name: "Carol", score: 30.0 },
//!     Member { name: "alice", score: 10.0 },
//! ];
//! let cols = vec![
//!     ColumnDef::new("name").typed(|m: &Member| CellValue::from(m.name)),
//!     ColumnDef::new("score").sortable_num(|m: &Member| m.score),
//! ];
//! let source = ClientSource::new(rows, cols);
//! let page = source.query(&QueryModel::new(10).with_sort(Sort::asc("name")));
//! assert_eq!(page.rows[0].name, "alice");
//! ```

#![forbid(unsafe_code)]

pub mod date;
pub mod dynamic;
pub mod export;
pub mod filter;
pub mod layout;
pub mod pipeline;
pub mod provider;
pub mod query;
pub mod state;
pub mod value;

pub use date::{GridDate, days_in_month, is_leap, step_month};
pub use dynamic::{
    DYNAMIC_SEARCH_TEXT, DynamicRow, dynamic_cell_value, dynamic_column_def, dynamic_search_text,
};
pub use export::{ExportData, ExportFormat, csv_field, project_export_data, to_csv, to_csv_bytes};
pub use filter::{Combine, CompiledFilter, Filter, FilterModel, FilterOp};
pub use layout::GridLayout;
pub use pipeline::{
    AggValue, Aggregate, FilterStage, MultiSort, MultiSortStage, Pipeline, Projection, QueryStage,
    aggregate, paginate,
};
pub use provider::{DataProvider, FacetedSummary, GridPage, GridQuery, LocalProvider, RowGroup};
pub use query::{
    ClientSource, ColumnDef, DataSource, Key, QueryModel, RemoteSource, ResultSet, Sort,
};
pub use state::{GridState, ViewMode};
pub use value::{CellValue, cmp_ignore_case, contains_ignore_case, starts_with_ignore_case};

/// Convenient re-export of all core data grid types, traits, and helpers.
pub mod prelude {
    pub use crate::date::{GridDate, days_in_month, is_leap, step_month};
    pub use crate::dynamic::{
        DYNAMIC_SEARCH_TEXT, DynamicRow, dynamic_cell_value, dynamic_column_def,
        dynamic_search_text,
    };
    pub use crate::export::{
        ExportData, ExportFormat, csv_field, project_export_data, to_csv, to_csv_bytes,
    };
    pub use crate::filter::{Combine, CompiledFilter, Filter, FilterModel, FilterOp};
    pub use crate::layout::GridLayout;
    pub use crate::pipeline::{
        AggValue, Aggregate, FilterStage, MultiSort, MultiSortStage, Pipeline, Projection,
        QueryStage, aggregate, paginate,
    };
    pub use crate::provider::{
        DataProvider, FacetedSummary, GridPage, GridQuery, LocalProvider, RowGroup,
    };
    pub use crate::query::{
        ClientSource, ColumnDef, DataSource, Key, QueryModel, RemoteSource, ResultSet, Sort,
    };
    pub use crate::state::{GridState, ViewMode};
    pub use crate::value::{
        CellValue, cmp_ignore_case, contains_ignore_case, starts_with_ignore_case,
    };
}
