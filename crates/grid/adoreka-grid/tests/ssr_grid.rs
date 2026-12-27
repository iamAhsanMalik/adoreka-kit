//! SSR, ARIA, CSV, virtualization, and hook tests for `adoreka-grid`.

use std::rc::Rc;

use adoreka_grid::{
    Aggregate, Body, Cell, DataGrid, Footer, GridColumn, GridDensity, GroupHeader, Header,
    HeaderCell, HeadlessGridConfig, Pagination, Root, Row, Search, Spinner, Table, Toolbar,
    TotalsRow, Viewport, encode_csv, use_data_grid, virtual_window,
};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct RowItem {
    id: u32,
    name: String,
    score: f64,
}

fn sample_rows() -> Rc<[RowItem]> {
    vec![
        RowItem { id: 1, name: "Alpha".into(), score: 10.0 },
        RowItem { id: 2, name: "Beta".into(), score: 20.0 },
        RowItem { id: 3, name: "Gamma".into(), score: 30.0 },
    ]
    .into()
}

fn sample_cols() -> Vec<GridColumn<RowItem>> {
    vec![
        GridColumn::new("name", "Name", |r: &RowItem| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone())
            .editable(|r| r.name.clone()),
        GridColumn::new("score", "Score", |r: &RowItem| rsx! { "{r.score}" })
            .sortable_num(|r| r.score)
            .aggregate(Aggregate::Sum),
    ]
}

#[test]
fn encode_csv_escapes_commas_and_quotes() {
    let csv = encode_csv(&["Name", "Note"], &[vec!["Alice, Jr.".into(), "Says \"hi\"".into()]]);
    assert_eq!(csv, "Name,Note\n\"Alice, Jr.\",\"Says \"\"hi\"\"\"\n");
}

#[test]
fn virtual_window_computes_exact_spacers() {
    let (start, end, top, bottom) = virtual_window(10_000, 40.0, 400.0, 2000.0, 2);
    assert_eq!(start, 48);
    assert_eq!(end, 63);
    assert!((top - 48.0 * 40.0).abs() < 1e-9);
    assert!((bottom - f64::from(10_000 - 63) * 40.0).abs() < 1e-9);

    let (empty_s, empty_e, empty_top, empty_bottom) = virtual_window(0, 40.0, 400.0, 0.0, 2);
    assert_eq!((empty_s, empty_e), (0, 0));
    assert!(empty_top.abs() < 1e-9 && empty_bottom.abs() < 1e-9);
}

#[test]
fn compound_grid_ssr_renders_wai_aria_and_totals() {
    #[component]
    fn App() -> Element {
        rsx! {
            Root::<RowItem> {
                rows: sample_rows(),
                columns: sample_cols(),
                row_id: |r: &RowItem| r.id.to_string(),
                density: GridDensity::Compact,
                selectable: true,
                Toolbar {
                    Search { placeholder: "Filter..." }
                }
                Viewport { max_height_px: 300.0,
                    Table {
                        Header {
                            tr { role: "row",
                                HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                                HeaderCell { column_key: Some("score".into()), sortable: true, "Score" }
                            }
                        }
                        Body {
                            GroupHeader { group_key: "g1".to_string(), col_span: 3, "Group 1" }
                            Row { row_id: "1".to_string(), index: 0,
                                Cell { row_index: 0, col_index: 0, "Alpha" }
                                Cell { row_index: 0, col_index: 1, "10" }
                            }
                        }
                        Footer {
                            TotalsRow { column_keys: vec!["name".into(), "score".into()], leading_cells: 1 }
                        }
                    }
                }
                Pagination {}
                Spinner {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"data-density="compact""#));
    assert!(html.contains(r#"role="grid""#));
    assert!(html.contains(r#"aria-multiselectable="true""#));
    assert!(html.contains(r#"aria-rowcount="4""#));
    assert!(html.contains(r#"aria-colcount="3""#));
    assert!(html.contains(r#"aria-rowindex="2""#));
    assert!(html.contains(r#"aria-sort="none""#));
    assert!(html.contains(r#"aria-expanded="true""#));
    assert!(html.contains(r#"tabindex="0""#));
    assert!(html.contains(r#"role="status""#));
    assert!(html.contains("60"));
    assert!(html.contains("Page 1 of 1 (3 rows)"));
}

#[test]
fn high_level_data_grid_ssr_renders_selectable_search_totals_and_export() {
    fn row_search(r: &RowItem) -> String {
        r.name.clone()
    }

    #[component]
    fn App() -> Element {
        rsx! {
            DataGrid::<RowItem> {
                rows: sample_rows(),
                columns: sample_cols(),
                row_id: |r: &RowItem| r.id.to_string(),
                page_size: 2,
                selectable: true,
                search_text: Some(row_search as fn(&RowItem) -> String),
                export_csv_filename: Some("items.csv"),
                on_cell_edit: move |(_id, _col, _val)| {},
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"role="grid""#));
    assert!(html.contains(r#"aria-multiselectable="true""#));
    assert!(html.contains(r#"aria-colcount="3""#));
    assert!(html.contains(r#"data-slot="data-grid-search""#));
    assert!(html.contains(r#"data-slot="data-grid-editable-cell""#));
    assert!(html.contains(r#"data-slot="data-grid-pagination-next""#));
    assert!(html.contains("Export CSV"));
    assert!(html.contains("Page 1 of 2 (3 rows)"));
    assert!(html.contains("60"));
}

#[test]
fn use_data_grid_hook_ssr_smoke_and_export_csv() {
    #[component]
    fn HookDemo() -> Element {
        let ctrl = use_data_grid(
            HeadlessGridConfig::new(sample_rows(), |r: &RowItem| r.id.to_string())
                .search_text(|r: &RowItem| r.name.clone())
                .sort_key("name", |r: &RowItem| r.name.clone())
                .sort_num("score", |r: &RowItem| r.score)
                .aggregate("score", Aggregate::Sum)
                .page_size(2),
        );
        let csv = ctrl.export_csv(&[("Name", |r: &RowItem| r.name.clone())]);
        let rows = ctrl.page_rows();
        rsx! {
            div {
                "data-total": "{ctrl.total()}",
                "data-visible": "{rows.len()}",
                pre { "{csv}" }
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { HookDemo {} });
    assert!(html.contains(r#"data-total="3""#));
    assert!(html.contains(r#"data-visible="2""#));
    assert!(html.contains("Name\nAlpha\nBeta\nGamma\n"));
}

#[cfg(feature = "styled")]
#[test]
fn styled_css_is_layered_and_non_empty() {
    let css = adoreka_grid::STYLED_CSS;
    assert!(css.contains("@layer adoreka.tokens, adoreka.components;"));
    assert!(css.contains("@supports (position: sticky)"));
    assert!(css.contains("prefers-reduced-motion: reduce"));
    assert!(!css.contains("!important"));
}
