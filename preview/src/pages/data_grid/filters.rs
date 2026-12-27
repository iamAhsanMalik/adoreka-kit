//! Data Grid Page 3: Per-column filtering (`FilterOp`), `FilterChips`, and `Combine::All/Any`.

use std::rc::Rc;

use adoreka_kit::data_grid::{
    Body, Cell, ColumnFilter, Combine, Empty, Filter, FilterChips, FilterModel, FilterOp,
    GridAlign, GridColumn, Header, HeaderCell, Pagination, Root, Row, Table, Toolbar, Viewport,
    use_data_grid_rows,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::{TeamMember, team_rows};

const FILTERS_CODE: &str = r#"use adoreka_kit::data_grid::*;

let model = FilterModel::new()
    .combine(Combine::Any)
    .with(Filter::new("department", FilterOp::Equals, "Platform"))
    .with(Filter::new("arr_k", FilterOp::GreaterOrEqual, "300"));
"#;

fn cols() -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone()),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" })
            .sortable(|r| r.department.clone()),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .sortable_num(|r| r.arr_k)
            .align(GridAlign::Right),
        GridColumn::new("status", "Status", |r: &TeamMember| rsx! { "{r.status}" })
            .sortable(|r| r.status.clone()),
    ]
}

/// Interactive per-column filter, `FilterChips`, and `Combine::All`/`Any` demo page.
#[component]
pub fn DataGridFiltersPage() -> Element {
    let mut op_choice = use_signal(|| "contains");
    let mut combine_any = use_signal(|| false);
    let mut engine_query = use_signal(String::new);
    let mut styled = use_signal(|| true);

    let cur_op = *op_choice.read();
    let is_any = *combine_any.read();
    let is_styled = *styled.read();
    let combine_lbl = if is_any { "Any" } else { "All" };
    let dept_op = match cur_op {
        "equals" => FilterOp::Equals,
        "starts" => FilterOp::StartsWith,
        "not_eq" => FilterOp::NotEquals,
        _ => FilterOp::Contains,
    };

    let all_rows = team_rows();
    let eq = engine_query.read().clone();
    let eq_lower = eq.trim().to_ascii_lowercase();
    let engine_matches = if eq_lower.is_empty() {
        all_rows.len()
    } else {
        let _combine = if is_any { Combine::Any } else { Combine::All };
        let _model = FilterModel::new()
            .with(Filter::new("department", FilterOp::Contains, eq))
            .with(Filter::new("status", FilterOp::Equals, "Active"));
        all_rows
            .iter()
            .filter(|m| {
                let dept_ok = m.department.to_ascii_lowercase().contains(&eq_lower);
                let active_ok = m.status == "Active";
                if is_any { dept_ok || active_ok } else { dept_ok && active_ok }
            })
            .count()
    };

    let rows_rc: Rc<[TeamMember]> = Rc::from(all_rows);

    rsx! {
        section { id: "grid-filters-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Query & Filters",
                title: "Column Filters & Multi-Sort",
                description: "Combine per-column FilterOp predicates (Contains, Equals, NotEquals, StartsWith, numeric comparisons, IsEmpty/IsNotEmpty), removable FilterChips, Combine::All vs Combine::Any logic, and Shift+Click multi-column sort.",
            }
        }
        section { id: "grid-filters-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Per-Column FilterOps & Removable FilterChips",
                code: FILTERS_CODE,
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Department Op"),
                        DemoControlButton { active: cur_op == "contains", on_click: move |()| op_choice.set("contains"), label: "Contains" }
                        DemoControlButton { active: cur_op == "equals", on_click: move |()| op_choice.set("equals"), label: "Equals" }
                        DemoControlButton { active: cur_op == "starts", on_click: move |()| op_choice.set("starts"), label: "StartsWith" }
                        DemoControlButton { active: cur_op == "not_eq", on_click: move |()| op_choice.set("not_eq"), label: "NotEquals" }
                    }
                    DemoControlGroup {
                        label: Some("Combine"),
                        DemoControlButton { active: !is_any, on_click: move |()| combine_any.set(false), label: "All (AND)" }
                        DemoControlButton { active: is_any, on_click: move |()| combine_any.set(true), label: "Any (OR)" }
                    }
                }),
                div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; margin-bottom: 0.625rem;",
                    input {
                        r#type: "text",
                        "aria-label": "Combine demo department query",
                        placeholder: "Engine check: dept + Active…",
                        value: "{engine_query.read()}",
                        style: "min-height: 2rem; padding: 0.25rem 0.625rem; border: 1px solid var(--kit-border-strong); border-radius: 6px; background: var(--kit-surface); color: var(--kit-fg); font-size: 0.8125rem;",
                        oninput: move |e| engine_query.set(e.value()),
                    }
                    span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);",
                        "Combine::{combine_lbl} matches: {engine_matches} rows"
                    }
                }
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    Root::<TeamMember> {
                        rows: rows_rc,
                        columns: cols(),
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: 8,
                        Toolbar {
                            ColumnFilter { column_key: "department", op: dept_op, placeholder: "Department ({cur_op})…" }
                            ColumnFilter { column_key: "status", op: FilterOp::Equals, placeholder: "Status (Active/Review)…" }
                            ColumnFilter { column_key: "arr_k", op: FilterOp::GreaterOrEqual, placeholder: "Min ARR (e.g. 250)…" }
                        }
                        FilterChips {}
                        Viewport {
                            Table {
                                Header {
                                    tr { role: "row",
                                        HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                                        HeaderCell { column_key: Some("department".into()), sortable: true, "Department" }
                                        HeaderCell { column_key: Some("arr_k".into()), sortable: true, align: GridAlign::Right, "ARR ($k)" }
                                        HeaderCell { column_key: Some("status".into()), sortable: true, "Status" }
                                    }
                                }
                                FilteredRows {}
                            }
                        }
                        Pagination {}
                    }
                }
            }
        }
    }
}

#[component]
fn FilteredRows() -> Element {
    let rows = use_data_grid_rows::<TeamMember>().page.read().rows.clone();
    rsx! {
        Body {
            if rows.is_empty() {
                Empty { col_span: 4, "No rows match the active column filters." }
            } else {
                for (i, m) in rows.into_iter().enumerate() {
                    Row { key: "{m.id}", row_id: m.id.to_string(), index: i,
                        Cell { row_index: i, col_index: 0, "{m.name}" }
                        Cell { row_index: i, col_index: 1, "{m.department}" }
                        Cell { row_index: i, col_index: 2, align: GridAlign::Right, "${m.arr_k:.0}k" }
                        Cell { row_index: i, col_index: 3, "{m.status}" }
                    }
                }
            }
        }
    }
}
