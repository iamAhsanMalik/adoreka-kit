//! Code snippets displayed inside Data Grid documentation `PreviewWindow` blocks.

/// Styled high-level `DataGrid` snippet using unified `adoreka_kit::data_grid::*` imports.
pub const GRID_STYLED_SNIPPET: &str = r#"use std::rc::Rc;
use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

rsx! {
    div { class: "adoreka-styled",
        DataGrid::<TeamMember> {
            rows: Rc::from(rows),
            columns,
            row_id: |r: &TeamMember| r.id.to_string(),
            page_size: 4,
            density: GridDensity::Comfortable,
            selectable: true,
            search_text: Some(search_member as fn(&TeamMember) -> String),
            export_csv_filename: Some("adoreka-team.csv"),
            on_cell_edit: move |(id, col, val)| { /* update row */ },
        }
    }
}"#;

/// Headless `DataGrid` snippet (zero CSS overhead).
pub const GRID_HEADLESS_SNIPPET: &str = r#"use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

// Headless build: cargo add adoreka-kit --no-default-features --features data-grid
rsx! {
    DataGrid::<TeamMember> {
        rows: Rc::from(rows),
        columns,
        row_id: |r: &TeamMember| r.id.to_string(),
        page_size: 4,
        selectable: true,
        search_text: Some(search_member as fn(&TeamMember) -> String),
        export_csv_filename: Some("adoreka-team.csv"),
    }
}"#;

/// Styled 10K-row virtualized grid snippet.
pub const VIRTUAL_STYLED_SNIPPET: &str = r#"use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

rsx! {
    div { class: "adoreka-styled",
        DataGrid::<VirtualOrder> {
            rows: orders_10k,
            columns,
            row_id: |o: &VirtualOrder| o.id.to_string(),
            virtualize: true,
            page_size: 10_000,
            row_height: 40.0,
            viewport_height: 320.0,
            search_text: Some(search_order as fn(&VirtualOrder) -> String),
        }
    }
}"#;

/// Headless 10K-row virtualized grid snippet.
pub const VIRTUAL_HEADLESS_SNIPPET: &str = r"use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

rsx! {
    DataGrid::<VirtualOrder> {
        rows: orders_10k,
        columns,
        row_id: |o: &VirtualOrder| o.id.to_string(),
        virtualize: true,
        page_size: 10_000,
        row_height: 40.0,
        viewport_height: 320.0,
    }
}";

/// Styled `use_data_grid` custom card gallery snippet.
pub const HOOK_STYLED_SNIPPET: &str = r#"use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

let mut ctrl = use_data_grid(
    HeadlessGridConfig::new(rows, |r: &TeamMember| r.id.to_string())
        .search_text(|r: &TeamMember| format!("{} {}", r.name, r.department))
        .sort_key("name", |r: &TeamMember| r.name.clone())
        .sort_num("arr_k", |r: &TeamMember| r.arr_k)
        .page_size(4),
);

rsx! {
    div { class: "adoreka-styled dx-grid-hook-demo",
        input { oninput: move |e| ctrl.set_search(e.value()) }
        div { class: "dx-grid-hook-cards",
            for row in ctrl.page_rows() {
                div { class: "dx-grid-hook-card", "{row.name}" }
            }
        }
    }
}"#;

/// Headless `use_data_grid` snippet with zero table DOM or CSS.
pub const HOOK_HEADLESS_SNIPPET: &str = r#"use adoreka_kit::data_grid::*;
use dioxus::prelude::*;

let mut ctrl = use_data_grid(
    HeadlessGridConfig::new(rows, |r: &TeamMember| r.id.to_string())
        .search_text(|r: &TeamMember| r.name.clone())
        .sort_num("arr_k", |r: &TeamMember| r.arr_k)
        .page_size(4),
);

let csv = ctrl.export_csv(&[("Name", |r: &TeamMember| r.name.clone())]);"#;

/// Compound 21-part anatomy snippet.
pub const GRID_ANATOMY_SNIPPET: &str = r#"use adoreka_kit::data_grid::{
    Body, Cell, ColumnChooser, DetailRow, EditableCell, Empty, FilterChips,
    Footer, GroupHeader, Header, HeaderCell, Pagination, Root, Row, Search,
    Table, Toolbar, TotalsRow, Viewport, VirtualBody,
};

rsx! {
    Root { rows, columns, row_id, selectable: true,
        Toolbar {
            Search {}
            FilterChips {}
            ColumnChooser { columns: vec![("name".into(), "Name".into())] }
        }
        Viewport { max_height_px: 360.0,
            Table {
                Header { tr { role: "row", HeaderCell { column_key: Some("name".into()), sortable: true, "Name" } } }
                Body {
                    GroupHeader { group_key: "core", col_span: 2, "Core Team" }
                    Row { row_id: "1", index: 0,
                        Cell { row_index: 0, col_index: 0, "Alice Chen" }
                        EditableCell { row_id: "1", column_key: "name", value: "Alice", row_index: 0, col_index: 1, on_commit, "Alice" }
                    }
                    DetailRow { row_id: "1", col_span: 2, "Expanded details" }
                    Empty { col_span: 2, "No matching rows." }
                }
                Footer { TotalsRow { column_keys: vec!["name".into(), "arr_k".into()], leading_cells: 1 } }
            }
        }
        Pagination {}
    }
}"#;
