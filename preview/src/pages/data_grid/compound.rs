//! Data Grid Page 2: Live composition of all compound RSX parts.

use std::rc::Rc;

use adoreka_kit::data_grid::{
    Aggregate, Body, Cell, ColumnFilter, EditableCell, Empty, FilterChips, FilterOp, Footer,
    GridAlign, GridColumn, Header, HeaderCell, Key, Pagination, Root, Row, Search, Table, Toolbar,
    TotalsRow, Viewport, use_data_grid_rows,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::{TeamMember, team_rows};

const COMPOUND_STYLED: &str = r#"use adoreka_kit::data_grid::*;

rsx! {
    Root { rows, columns, row_id: |r| r.id.to_string(), page_size: 5,
        Toolbar {
            Search { aria_label: "Search members" }
            ColumnFilter { column_key: "department", op: FilterOp::Contains, placeholder: "Department..." }
        }
        FilterChips {}
        Viewport {
            Table {
                Header { tr { role: "row", HeaderCell { column_key: Some("name"), sortable: true, "Name" } } }
                Body { /* Row, Cell, EditableCell, or Empty */ }
                Footer { TotalsRow { column_keys: vec!["name", "department", "arr_k"] } }
            }
        }
        Pagination {}
    }
}"#;

fn search_member(m: &TeamMember) -> String {
    format!("{} {} {}", m.name, m.department, m.status)
}

fn compound_cols() -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone()),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" })
            .sortable(|r| r.department.clone()),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .sortable_num(|r| r.arr_k)
            .aggregate(Aggregate::Sum)
            .align(GridAlign::Right),
    ]
}

/// Interactive demo wiring the full compound RSX part hierarchy explicitly.
#[component]
pub fn DataGridCompoundPage() -> Element {
    let rows = use_signal(team_rows);
    let mut styled = use_signal(|| true);
    let is_styled = *styled.read();
    let rows_rc: Rc<[TeamMember]> = Rc::from(rows.read().clone());

    rsx! {
        section { id: "grid-compound-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Compound API",
                title: "Compound RSX Composition",
                description: "Compose Root, Toolbar, Search, ColumnFilter, FilterChips, Viewport, Table, Header, HeaderCell, Body, Row, Cell, EditableCell, Empty, Footer, TotalsRow, and Pagination with 100% layout ownership.",
            }
        }
        section { id: "grid-compound-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Full Compound Composition (Double-click Name to edit)",
                code: COMPOUND_STYLED,
                headless_code: Some(COMPOUND_STYLED),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    Root::<TeamMember> {
                        rows: rows_rc,
                        columns: compound_cols(),
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: 5,
                        search_text: Some(search_member as fn(&TeamMember) -> String),
                        Toolbar {
                            Search { aria_label: "Search members" }
                            ColumnFilter { column_key: "department", op: FilterOp::Contains, placeholder: "Filter department…" }
                        }
                        FilterChips {}
                        Viewport {
                            Table {
                                Header {
                                    tr { role: "row",
                                        HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                                        HeaderCell { column_key: Some("department".into()), sortable: true, "Department" }
                                        HeaderCell { column_key: Some("arr_k".into()), sortable: true, align: GridAlign::Right, "ARR ($k)" }
                                    }
                                }
                                CompoundRowsBody { rows }
                                Footer {
                                    TotalsRow { column_keys: vec!["name".into(), "department".into(), "arr_k".into()] }
                                }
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
fn CompoundRowsBody(mut rows: Signal<Vec<TeamMember>>) -> Element {
    let rows_ctx = use_data_grid_rows::<TeamMember>();
    let page_rows = rows_ctx.page.read().rows.clone();

    rsx! {
        Body {
            if page_rows.is_empty() {
                Empty { col_span: 3, "No matching team members." }
            } else {
                for (idx, member) in page_rows.into_iter().enumerate() {
                    Row { key: "{member.id}", row_id: member.id.to_string(), index: idx,
                        EditableCell {
                            row_id: member.id.to_string(),
                            column_key: "name",
                            value: member.name.clone(),
                            row_index: idx,
                            col_index: 0,
                            on_commit: move |(id, _col, val): (String, Key, String)| {
                                rows.with_mut(|list| {
                                    if let Some(m) = list.iter_mut().find(|r| r.id.to_string() == id) {
                                        m.name = val;
                                    }
                                });
                            },
                            "{member.name}"
                        }
                        Cell { row_index: idx, col_index: 1, "{member.department}" }
                        Cell { row_index: idx, col_index: 2, align: GridAlign::Right, "${member.arr_k:.0}k" }
                    }
                }
            }
        }
    }
}
