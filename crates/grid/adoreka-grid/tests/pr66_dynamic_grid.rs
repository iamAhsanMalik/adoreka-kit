//! SSR and column-equality tests for monomorphic `DataGrid<DynamicRow>` and `Root<DynamicRow>`.

#![forbid(unsafe_code)]

use std::rc::Rc;

use adoreka_grid::{
    Aggregate, Body, Cell, CellValue, DYNAMIC_ROW_ID, DYNAMIC_SEARCH_TEXT, DataGrid, DynamicRow,
    GridAlign, GridColumn, Header, HeaderCell, HeadlessGridConfig, Root, Row, Table,
    dynamic_cell_render, dynamic_cell_text, dynamic_cell_value, dynamic_search_text, use_data_grid,
};
use dioxus::prelude::*;

fn dynamic_dataset() -> Rc<[DynamicRow]> {
    Rc::from(vec![
        DynamicRow::new(
            "inv-1",
            [
                ("customer", CellValue::Text("Acme Corp".into())),
                ("amount", CellValue::Number(1200.5)),
            ],
        ),
        DynamicRow::new(
            "inv-2",
            [("customer", CellValue::Text("Globex".into())), ("amount", CellValue::Number(799.5))],
        ),
    ])
}

#[test]
fn data_grid_dynamic_row_ssr_renders_headers_cells_totals_and_chrome() {
    #[component]
    fn App() -> Element {
        let rows = dynamic_dataset();
        let cols = vec![
            GridColumn::<DynamicRow>::dynamic("customer", "Customer").editable_dynamic(),
            GridColumn::<DynamicRow>::dynamic("amount", "Amount")
                .aggregate(Aggregate::Sum)
                .align(GridAlign::Right)
                .width(120.0),
        ];
        rsx! {
            DataGrid::<DynamicRow> {
                rows,
                columns: cols,
                row_id: DYNAMIC_ROW_ID,
                search_text: DYNAMIC_SEARCH_TEXT,
                export_csv_filename: Some("invoices.csv"),
                on_cell_edit: move |(_, _, _)| {},
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);

    assert!(html.contains("role=\"grid\""), "missing grid role");
    assert!(html.contains("Customer"), "missing Customer header");
    assert!(html.contains("Amount"), "missing Amount header");
    assert!(html.contains("Acme Corp"), "missing Acme Corp cell");
    assert!(html.contains("Globex"), "missing Globex cell");
    assert!(html.contains("2000"), "missing Sum totals row value");
    assert!(html.contains("data-slot=\"data-grid-export-btn\""), "missing export button");
    assert!(html.contains("data-slot=\"data-grid-search\""), "missing search input");
    assert!(html.contains("Page 1 of 1 (2 rows)"), "missing pagination status");
}

#[test]
fn headless_root_dynamic_row_ssr_renders_compound_parts() {
    #[component]
    fn App() -> Element {
        let rows = dynamic_dataset();
        let cols = vec![GridColumn::<DynamicRow>::dynamic("customer", "Customer")];
        rsx! {
            Root::<DynamicRow> {
                rows: rows.clone(),
                columns: cols,
                row_id: DYNAMIC_ROW_ID,
                Table {
                    Header {
                        tr { role: "row",
                            HeaderCell { column_key: Some("customer".into()), sortable: true, "Customer" }
                        }
                    }
                    Body {
                        for (idx, row) in rows.iter().enumerate() {
                            Row {
                                key: "{row.id()}",
                                row_id: row.id().to_owned(),
                                index: idx,
                                Cell { row_index: idx, col_index: 0, {dynamic_cell_render(row, "customer")} }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("Acme Corp"));
    assert!(html.contains("Globex"));
}

fn alt_cell_render(row: &DynamicRow, key: &str) -> Element {
    let text = row.text(key);
    rsx! { strong { "{text}" } }
}

fn custom_override_render(row: &DynamicRow) -> Element {
    rsx! { em { "{row.id()}" } }
}

fn alt_keyed_value(_row: &DynamicRow, _key: &str) -> CellValue {
    CellValue::Empty
}

fn alt_keyed_text(_row: &DynamicRow, _key: &str) -> String {
    "alt".into()
}

#[test]
fn grid_column_dynamic_partial_eq_and_to_column_def() {
    let base = GridColumn::<DynamicRow>::dynamic("amount", "Amount").editable_dynamic();
    assert_eq!(base, base.clone());
    assert!(base.is_sortable());
    assert!(base.is_editable());

    let diff_render = base.clone().keyed_render(alt_cell_render);
    assert_ne!(base, diff_render);

    let diff_val = base.clone().keyed_value(alt_keyed_value);
    assert_ne!(base, diff_val);

    let diff_edit = base.clone().keyed_editable(alt_keyed_text);
    assert_ne!(base, diff_edit);

    let overridden = base.clone().render_with(custom_override_render);
    assert!(overridden.keyed_render.is_none());
    assert_ne!(base, overridden);

    let def = base.to_column_def();
    assert!(def.has_projection());
    let row = DynamicRow::new("r1", [("amount", CellValue::Number(99.5))]);
    assert_eq!(def.project(&row), dynamic_cell_value(&row, "amount"));
    assert_eq!(base.initial_edit_value(&row), Some(dynamic_cell_text(&row, "amount")));
}

#[test]
fn use_data_grid_supports_dynamic_row_and_export_csv_dynamic() {
    #[component]
    fn App() -> Element {
        let cfg = HeadlessGridConfig::<DynamicRow>::new(dynamic_dataset(), DYNAMIC_ROW_ID)
            .dynamic_columns(["customer", "amount"])
            .search_text(dynamic_search_text)
            .aggregate("amount", Aggregate::Sum);
        let grid = use_data_grid(cfg);
        let csv = grid.export_csv_dynamic(&[("Customer", "customer"), ("Amount", "amount")]);
        let total_sum = grid.aggregate_for("amount").map_or_else(String::new, |v| v.display());
        rsx! {
            div { "data-total": "{grid.total()}", "data-sum": "{total_sum}", "{csv}" }
        }
    }

    let mut vdom = VirtualDom::new(App);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains("data-total=\"2\""), "expected 2 rows in controller: {html}");
    assert!(html.contains("data-sum=\"2000\""), "expected sum=2000 in controller: {html}");
    assert!(html.contains("Customer,Amount"), "missing CSV header: {html}");
    assert!(html.contains("Acme Corp,1200.5"), "missing Acme CSV row: {html}");
}
