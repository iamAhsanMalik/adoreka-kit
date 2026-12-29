//! Reactivity and regression tests for PR #52 (`adoreka-grid`).

use std::rc::Rc;

use adoreka_grid::{
    CellValue, DataGridProps, Filter, FilterChips, GridColumn, GridDensity, HeadlessGridConfig,
    Pagination, Root, RootProps, use_data_grid_context,
};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct Row {
    id: u32,
    name: String,
}

fn sample_rows() -> Rc<[Row]> {
    (1..=6).map(|id| Row { id, name: format!("Item {id}") }).collect()
}

fn sample_cols() -> Vec<GridColumn<Row>> {
    vec![
        GridColumn::new("name", "Name", |r: &Row| rsx! { "{r.name}" }).sortable(|r| r.name.clone()),
    ]
}

#[test]
fn root_syncs_dynamic_density_and_page_size_props() {
    #[component]
    fn Host() -> Element {
        let mut density = use_signal(|| GridDensity::Comfortable);
        let mut page_size = use_signal(|| 2_usize);
        let mut switched = use_signal(|| false);
        use_effect(move || {
            if !*switched.peek() {
                switched.set(true);
                density.set(GridDensity::Compact);
                page_size.set(6);
            }
        });
        let rows = use_hook(sample_rows);
        rsx! {
            Root::<Row> {
                rows,
                columns: sample_cols(),
                row_id: |r: &Row| r.id.to_string(),
                density: *density.read(),
                page_size: *page_size.read(),
                Pagination {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains(r#"data-density="compact""#),
        "expected updated data-density=\"compact\", got: {html}"
    );
    assert!(
        html.contains("Page 1 of 1 (6 rows)"),
        "expected updated page_size to produce 1 page, got: {html}"
    );
}

#[test]
fn filter_chips_renders_filter_one_of_values() {
    #[component]
    fn SeedInFilter() -> Element {
        let mut ctx = use_data_grid_context();
        use_hook(move || {
            ctx.add_filter(Filter::one_of(
                "name",
                vec![CellValue::Text("Alpha".into()), CellValue::Text("Gamma".into())],
            ));
        });
        rsx! { FilterChips {} }
    }

    #[component]
    fn App() -> Element {
        rsx! {
            Root::<Row> {
                rows: sample_rows(),
                columns: sample_cols(),
                row_id: |r: &Row| r.id.to_string(),
                SeedInFilter {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(
        html.contains("name in Alpha, Gamma"),
        "expected FilterChips to join FilterOp::In values, got: {html}"
    );
}

#[test]
fn grid_column_implements_debug() {
    let col = sample_cols();
    let formatted = format!("{:?}", col[0]);
    assert!(formatted.contains("GridColumn"));
    assert!(formatted.contains("name"));
    assert!(formatted.contains("<fn>"));
}

fn row_id_fn(r: &Row) -> String {
    r.id.to_string()
}

fn check_root_eq() -> Element {
    let rows_a = sample_rows();
    let rows_b = sample_rows();
    assert!(!Rc::ptr_eq(&rows_a, &rows_b));

    let mut modified_vec = rows_a.to_vec();
    modified_vec[0].name = "Updated".into();
    let rows_modified: Rc<[Row]> = Rc::from(modified_vec);
    let rows_shorter: Rc<[Row]> = Rc::from(&rows_a[..3]);

    let cols = sample_cols();
    let selectable = ReadSignal::from(use_signal(|| false));
    let loading = ReadSignal::from(use_signal(|| false));
    let children = VNode::empty();
    let make_root = |rows: Rc<[Row]>| RootProps {
        rows,
        columns: cols.clone(),
        row_id: row_id_fn,
        page_size: 25,
        density: GridDensity::default(),
        selectable,
        loading,
        search_text: None,
        persist_key: None,
        remote_page: None,
        on_query: None,
        attributes: Vec::new(),
        children: children.clone(),
    };
    let root_a = make_root(Rc::clone(&rows_a));
    let root_b = make_root(Rc::clone(&rows_b));
    let root_mod = make_root(rows_modified);
    let root_short = make_root(rows_shorter);
    assert!(root_a == root_b);
    assert!(root_a != root_mod);
    assert!(root_a != root_short);
    rsx! {}
}

#[test]
fn rows_prop_uses_value_equality_fallback_for_fresh_rc_allocations() {
    let rows_a = sample_rows();
    let rows_b = sample_rows();
    assert!(!Rc::ptr_eq(&rows_a, &rows_b));

    let mut modified_vec = rows_a.to_vec();
    modified_vec[0].name = "Updated".into();
    let rows_modified: Rc<[Row]> = Rc::from(modified_vec);
    let rows_shorter: Rc<[Row]> = Rc::from(&rows_a[..3]);

    let cfg_a = HeadlessGridConfig::new(Rc::clone(&rows_a), row_id_fn);
    let cfg_b = HeadlessGridConfig::new(Rc::clone(&rows_b), row_id_fn);
    let cfg_mod = HeadlessGridConfig::new(Rc::clone(&rows_modified), row_id_fn);
    let cfg_short = HeadlessGridConfig::new(Rc::clone(&rows_shorter), row_id_fn);
    assert!(cfg_a == cfg_b);
    assert!(cfg_a != cfg_mod);
    assert!(cfg_a != cfg_short);

    let cols = sample_cols();
    let make_grid = |rows: Rc<[Row]>| DataGridProps {
        rows,
        columns: cols.clone(),
        row_id: row_id_fn,
        page_size: 25,
        density: GridDensity::default(),
        selectable: false,
        loading: false,
        virtualize: false,
        row_height: 40.0,
        viewport_height: 420.0,
        persist_key: None,
        export_csv_filename: None,
        show_totals: true,
        on_cell_edit: None,
        on_row_click: None,
        on_selection: None,
        empty: None,
        loading_slot: None,
        footer: None,
        toolbar: None,
        render_detail: None,
        search_text: None,
        search_placeholder: "Search...".to_string(),
        empty_message: "No rows found.".to_string(),
        remote_page: None,
        on_query: None,
        attributes: Vec::new(),
    };
    let grid_a = make_grid(rows_a);
    let grid_b = make_grid(rows_b);
    let grid_mod = make_grid(rows_modified);
    let grid_short = make_grid(rows_shorter);
    assert!(grid_a == grid_b);
    assert!(grid_a != grid_mod);
    assert!(grid_a != grid_short);

    let mut dom = VirtualDom::new(check_root_eq);
    dom.rebuild_in_place();
}
