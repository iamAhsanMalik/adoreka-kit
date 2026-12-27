//! Reactivity and regression tests for PR #52 (`adoreka-grid`).

use std::rc::Rc;

use adoreka_grid::{
    CellValue, Filter, FilterChips, GridColumn, GridDensity, Pagination, Root,
    use_data_grid_context,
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
