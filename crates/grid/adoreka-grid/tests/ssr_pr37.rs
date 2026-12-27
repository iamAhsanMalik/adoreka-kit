//! PR #37 parity & regression tests for `adoreka-grid` and `adoreka-grid-core`.

use std::rc::Rc;

use adoreka_grid::{
    Aggregate, Body, Cell, ColumnChooser, ColumnFilter, Combine, DataGrid, DetailRow, Empty,
    Filter, FilterChips, FilterOp, GridColumn, GridPage, Header, HeaderCell, HeadlessGridConfig,
    Key, Root, Row, Table, Toolbar, VirtualBody, use_data_grid, use_data_grid_context,
};
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct Item {
    id: u32,
    name: String,
    dept: String,
    score: f64,
}

fn items() -> Rc<[Item]> {
    vec![
        Item { id: 1, name: "Alpha".into(), dept: "Eng".into(), score: 10.0 },
        Item { id: 2, name: "Beta".into(), dept: "Ops".into(), score: 20.0 },
        Item { id: 3, name: "Gamma".into(), dept: "Eng".into(), score: 30.0 },
    ]
    .into()
}

fn cols() -> Vec<GridColumn<Item>> {
    vec![
        GridColumn::new("name", "Name", |r: &Item| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone())
            .csv(|r| format!("CSV:{}", r.name)),
        GridColumn::new(Key::Owned("score_dyn".to_string()), "Score", |r: &Item| {
            rsx! { "{r.score}" }
        })
        .sortable_num(|r| r.score)
        .aggregate(Aggregate::Sum),
    ]
}

#[test]
fn loading_with_zero_rows_renders_loading_state_not_empty() {
    #[component]
    fn App() -> Element {
        rsx! {
            DataGrid::<Item> {
                rows: Rc::from([]),
                columns: cols(),
                row_id: |r: &Item| r.id.to_string(),
                loading: true,
                empty_message: "No rows found.".to_string(),
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"data-slot="data-grid-loading-row""#));
    assert!(html.contains(r#"role="status""#));
    assert!(!html.contains("No rows found."));
}

#[test]
fn custom_loading_slot_and_detail_toggle_render() {
    #[component]
    fn LoadingApp() -> Element {
        rsx! {
            DataGrid::<Item> {
                rows: Rc::from([]),
                columns: cols(),
                row_id: |r: &Item| r.id.to_string(),
                loading: true,
                loading_slot: Some(rsx! { span { "Fetching records..." } }),
            }
        }
    }

    let loading_html = dioxus_ssr::render_element(rsx! { LoadingApp {} });
    assert!(loading_html.contains("Fetching records..."));

    #[component]
    fn DetailApp() -> Element {
        rsx! {
            DataGrid::<Item> {
                rows: items(),
                columns: cols(),
                row_id: |r: &Item| r.id.to_string(),
                render_detail: Some(Callback::new(|item: Item| rsx! { p { "Detail: {item.dept}" } })),
            }
        }
    }

    let detail_html = dioxus_ssr::render_element(rsx! { DetailApp {} });
    assert!(detail_html.contains(r#"data-slot="data-grid-expand-toggle""#));
    assert!(detail_html.contains(r#"aria-expanded="false""#));
}

#[test]
fn virtual_body_filter_parts_chooser_and_resize_aria_ssr() {
    #[component]
    fn SeedFiltersAndExpand() -> Element {
        let mut ctx = use_data_grid_context();
        use_hook(move || {
            ctx.set_filter_combine(Combine::Any);
            ctx.add_filter(Filter::new("name", FilterOp::Contains, "Al"));
            ctx.add_filter(Filter::new("name", FilterOp::Contains, "Ga"));
            ctx.toggle_row_expanded("1");
        });
        rsx! {
            Toolbar {
                ColumnFilter { column_key: "name", op: FilterOp::Contains }
                FilterChips {}
                ColumnChooser { columns: vec![("name".into(), "Name".into()), (Key::Owned("score_dyn".to_string()), "Score".into())] }
            }
            Table {
                Header {
                    tr { role: "row",
                        HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                        HeaderCell { column_key: Some(Key::Owned("score_dyn".to_string())), sortable: true, "Score" }
                    }
                }
                VirtualBody {
                    row_count: 3,
                    row_height: 40.0,
                    viewport_height: 200.0,
                    col_span: 2,
                    render_row: Callback::new(|i: usize| rsx! {
                        Row { row_id: (i + 1).to_string(), index: i,
                            Cell { row_index: i, col_index: 0, "Row {i}" }
                            Cell { row_index: i, col_index: 1, "10" }
                        }
                    }),
                }
                Body {
                    DetailRow { row_id: "1".to_string(), col_span: 2, "Expanded panel" }
                    Empty { col_span: 2, "Nothing here" }
                }
            }
        }
    }

    #[component]
    fn App() -> Element {
        rsx! {
            Root::<Item> {
                rows: items(),
                columns: cols(),
                row_id: |r: &Item| r.id.to_string(),
                SeedFiltersAndExpand {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"data-slot="data-grid-column-filter""#));
    assert!(html.contains(r#"data-slot="data-grid-filter-chip""#));
    assert!(html.contains(r#"data-slot="data-grid-column-chooser""#));
    assert!(html.contains(r#"role="separator""#));
    assert!(html.contains(r#"aria-orientation="vertical""#));
    assert!(html.contains(r#"data-slot="data-grid-virtual-body""#));
    assert!(html.contains(r#"data-slot="data-grid-detail-row""#));
    assert!(html.contains("Expanded panel"));
    assert!(html.contains(r#"data-slot="data-grid-empty""#));
    assert!(html.contains("Nothing here"));
}

#[test]
fn group_by_prepends_to_multi_sort_and_owned_key_works() {
    #[component]
    fn HookApp() -> Element {
        let mut ctrl = use_data_grid(
            HeadlessGridConfig::new(items(), |r: &Item| r.id.to_string())
                .sort_key("dept", |r: &Item| r.dept.clone())
                .sort_key(Key::Owned("name_dyn".to_string()), |r: &Item| r.name.clone())
                .sort_num("score", |r: &Item| r.score),
        );
        let q = use_hook(move || {
            ctrl.toggle_sort("score");
            ctrl.set_group_by(Some(Key::Borrowed("dept")));
            ctrl.current_query()
        });
        let first_sort = q.sort.sorts.first().map(|s| s.key().to_string()).unwrap_or_default();
        let second_sort = q.sort.sorts.get(1).map(|s| s.key().to_string()).unwrap_or_default();
        rsx! { div { "data-s0": "{first_sort}", "data-s1": "{second_sort}" } }
    }

    let html = dioxus_ssr::render_element(rsx! { HookApp {} });
    assert!(html.contains(r#"data-s0="dept""#));
    assert!(html.contains(r#"data-s1="score""#));
}

#[test]
fn remote_page_override_and_csv_projection_field_exist() {
    let custom_cols = cols();
    assert!(custom_cols[0].csv.is_some());
    assert_eq!((custom_cols[0].csv.unwrap_or(|_| String::new()))(&items()[0]), "CSV:Alpha");

    #[component]
    fn RemoteApp() -> Element {
        let remote = GridPage {
            rows: vec![items()[1].clone()],
            total: 42,
            page: 2,
            page_count: 5,
            aggregates: Vec::new(),
        };
        rsx! {
            DataGrid::<Item> {
                rows: Rc::from([]),
                columns: cols(),
                row_id: |r: &Item| r.id.to_string(),
                remote_page: Some(remote),
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { RemoteApp {} });
    assert!(html.contains("Beta"));
    assert!(html.contains("Page 3 of 5 (42 rows)"));
}
