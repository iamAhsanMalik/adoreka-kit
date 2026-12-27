//! Data Grid Page 4: Column visibility, sticky pinning, custom widths, `persist_key`, and `GroupHeader`.

use std::collections::BTreeMap;
use std::rc::Rc;

use adoreka_kit::data_grid::{
    Body, Cell, Empty, GridAlign, GridColumn, GroupHeader, Header, HeaderCell, Root, Row, Table,
    Viewport, use_data_grid_context, use_data_grid_rows,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::{TeamMember, team_rows};

const LAYOUT_CODE: &str = r#"use adoreka_kit::data_grid::*;

Root { rows, columns, row_id: |r| r.id.to_string(), persist_key: Some("team-layout"),
    /* Use ctx.toggle_column_visibility, ctx.toggle_column_pin, ctx.set_column_width, ctx.reset_layout */
    Viewport { Table { Header { /* ... */ } Body { GroupHeader { group_key, col_span: 4, /* ... */ } } } }
}"#;

fn layout_cols() -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &TeamMember| rsx! { "{r.role}" }),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" }),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .align(GridAlign::Right),
    ]
}

/// Interactive column layout persistence, pinning, resizing, and collapsible row grouping page.
#[component]
pub fn DataGridLayoutPage() -> Element {
    let mut grouped = use_signal(|| true);
    let mut show_empty = use_signal(|| false);
    let mut styled = use_signal(|| true);

    let is_grouped = *grouped.read();
    let is_empty = *show_empty.read();
    let is_styled = *styled.read();
    let rows_rc: Rc<[TeamMember]> =
        if is_empty { Rc::from(Vec::new()) } else { Rc::from(team_rows()) };

    rsx! {
        section { id: "grid-layout-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Layout & Grouping",
                title: "Pinning, Visibility & Row Grouping",
                description: "Toggle column visibility, sticky-left pinning, custom pixel widths, localStorage layout persistence (persist_key), collapsible GroupHeader rows, and Empty state handling.",
            }
        }
        section { id: "grid-layout-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Layout Persistence & Collapsible GroupHeader",
                code: LAYOUT_CODE,
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Grouping"),
                        DemoControlButton { active: is_grouped, on_click: move |()| grouped.set(true), label: "By Dept" }
                        DemoControlButton { active: !is_grouped, on_click: move |()| grouped.set(false), label: "Flat" }
                    }
                    DemoControlGroup {
                        label: Some("Dataset"),
                        DemoControlButton { active: !is_empty, on_click: move |()| show_empty.set(false), label: "Populated" }
                        DemoControlButton { active: is_empty, on_click: move |()| show_empty.set(true), label: "Empty State" }
                    }
                }),
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    Root::<TeamMember> {
                        rows: rows_rc,
                        columns: layout_cols(),
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: 20,
                        persist_key: Some("adoreka-docs-layout-v1"),
                        LayoutControls {}
                        Viewport {
                            LayoutTableBody { grouped: is_grouped }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LayoutControls() -> Element {
    let mut ctx = use_data_grid_context();
    let role_hidden = ctx.is_column_hidden("role");
    let name_pinned = ctx.is_column_pinned("name");
    let wide_name = ctx.column_width("name").is_some_and(|w| w >= 240.0);

    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.5rem; margin-bottom: 0.625rem;",
            button {
                r#type: "button",
                class: "ak-wm-pill",
                "aria-pressed": if role_hidden { "false" } else { "true" },
                onclick: move |_| ctx.toggle_column_visibility("role"),
                if role_hidden { "Show Role" } else { "Hide Role" }
            }
            button {
                r#type: "button",
                class: "ak-wm-pill",
                "aria-pressed": if name_pinned { "true" } else { "false" },
                onclick: move |_| ctx.toggle_column_pin("name"),
                if name_pinned { "Unpin Name" } else { "Pin Name Left" }
            }
            button {
                r#type: "button",
                class: "ak-wm-pill",
                "aria-pressed": if wide_name { "true" } else { "false" },
                onclick: move |_| ctx.set_column_width("name", if wide_name { 160.0 } else { 260.0 }),
                if wide_name { "Name Width: 260px" } else { "Name Width: 160px" }
            }
            button { r#type: "button", class: "ak-wm-pill", onclick: move |_| ctx.reset_layout(), "Reset Layout" }
        }
    }
}

#[component]
fn LayoutTableBody(grouped: bool) -> Element {
    let ctx = use_data_grid_context();
    let rows = use_data_grid_rows::<TeamMember>().page.read().rows.clone();
    let show_role = !ctx.is_column_hidden("role");
    let pin_name = ctx.is_column_pinned("name");
    let span = 3 + usize::from(show_role);

    let mut buckets: BTreeMap<String, Vec<TeamMember>> = BTreeMap::new();
    for m in &rows {
        buckets.entry(m.department.clone()).or_default().push(m.clone());
    }

    rsx! {
        Table {
            Header {
                tr { role: "row",
                    HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                    if show_role { HeaderCell { column_key: Some("role".into()), "Role" } }
                    HeaderCell { column_key: Some("department".into()), "Department" }
                    HeaderCell { column_key: Some("arr_k".into()), align: GridAlign::Right, "ARR ($k)" }
                }
            }
            Body {
                if rows.is_empty() {
                    Empty { col_span: span, "No records yet. Toggle back to Populated to restore sample data." }
                } else if grouped {
                    for (dept, members) in buckets {
                        GroupHeader { key: "g-{dept}", group_key: dept.clone(), col_span: span, "{dept} ({members.len()})" }
                        if !ctx.is_group_collapsed(&dept) {
                            for (i, m) in members.into_iter().enumerate() {
                                Row { key: "{m.id}", row_id: m.id.to_string(), index: i,
                                    Cell { row_index: i, col_index: 0, pinned: pin_name, "{m.name}" }
                                    if show_role { Cell { row_index: i, col_index: 1, "{m.role}" } }
                                    Cell { row_index: i, col_index: 2, "{m.department}" }
                                    Cell { row_index: i, col_index: 3, align: GridAlign::Right, "${m.arr_k:.0}k" }
                                }
                            }
                        }
                    }
                } else {
                    for (i, m) in rows.into_iter().enumerate() {
                        Row { key: "{m.id}", row_id: m.id.to_string(), index: i,
                            Cell { row_index: i, col_index: 0, pinned: pin_name, "{m.name}" }
                            if show_role { Cell { row_index: i, col_index: 1, "{m.role}" } }
                            Cell { row_index: i, col_index: 2, "{m.department}" }
                            Cell { row_index: i, col_index: 3, align: GridAlign::Right, "${m.arr_k:.0}k" }
                        }
                    }
                }
            }
        }
    }
}
