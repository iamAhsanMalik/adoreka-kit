//! Data Grid Page 5: Server-side `on_query`/`remote_page` + `Spinner` + `adoreka-grid-core` Pipeline.

use std::rc::Rc;

use adoreka_kit::data_grid::{
    Body, Cell, GridAlign, GridColumn, GridPage, GridQuery, Header, HeaderCell, Pagination, Root,
    Row, Search, Spinner, Table, Toolbar, Viewport, use_data_grid_rows,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::{TeamMember, team_rows};

const REMOTE_CODE: &str = r#"use adoreka_kit::data_grid::*;

rsx! {
    Root {
        rows: Rc::from(Vec::new()),
        columns,
        row_id: |r| r.id.to_string(),
        remote_page: Some(server_page),
        on_query: move |q: GridQuery| fetch_from_api(q),
        Toolbar {
            Search {}
            if loading { Spinner {} span { "Fetching page..." } }
        }
        Viewport { Table { /* Header + Body */ } }
        Pagination {}
    }
}"#;

fn remote_cols() -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone()),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" })
            .sortable(|r| r.department.clone()),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .sortable_num(|r| r.arr_k)
            .align(GridAlign::Right),
    ]
}

/// Interactive server-side remote pagination/query inspector page.
#[component]
pub fn DataGridRemotePage() -> Element {
    let mut loading = use_signal(|| false);
    let mut last_query = use_signal(|| "Waiting for first GridQuery…".to_owned());
    let mut styled = use_signal(|| true);
    let all = use_signal(team_rows);
    let mut current_page = use_signal(|| {
        let slice = team_rows();
        let total = slice.len();
        GridPage {
            rows: slice.into_iter().take(4).collect(),
            total,
            page: 0,
            page_count: total.div_ceil(4).max(1),
            aggregates: Vec::new(),
        }
    });

    let is_loading = *loading.read();
    let is_styled = *styled.read();
    let remote = current_page.read().clone();
    let empty_rows: Rc<[TeamMember]> = Rc::from(Vec::new());

    rsx! {
        section { id: "grid-remote-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Server-Side & Plugins",
                title: "Remote Query & Pipeline Mode",
                description: "Drive server-side SQL/HTTP pagination via on_query: EventHandler<GridQuery> and remote_page: Option<GridPage<T>> with Spinner overlay and live query payload inspection.",
            }
        }
        section { id: "grid-remote-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Simulated Remote Grid + Query Payload Inspector",
                code: REMOTE_CODE,
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Loading"),
                        DemoControlButton { active: !is_loading, on_click: move |()| loading.set(false), label: "Idle" }
                        DemoControlButton { active: is_loading, on_click: move |()| loading.set(true), label: "Simulate Spinner" }
                    }
                }),
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    Root::<TeamMember> {
                        rows: empty_rows,
                        columns: remote_cols(),
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: 4,
                        remote_page: Some(remote),
                        on_query: move |q: GridQuery| {
                            let needle = q.search.trim().to_ascii_lowercase();
                            let mut filtered: Vec<TeamMember> = all
                                .read()
                                .iter()
                                .filter(|m| {
                                    needle.is_empty()
                                        || m.name.to_ascii_lowercase().contains(&needle)
                                        || m.department.to_ascii_lowercase().contains(&needle)
                                })
                                .cloned()
                                .collect();
                            let total = filtered.len();
                            let start = q.page.saturating_mul(q.page_size).min(total);
                            let end = (start + q.page_size).min(total);
                            let slice = filtered.drain(start..end).collect();
                            last_query.set(format!(
                                "GridQuery {{ search: {:?}, page: {}, page_size: {}, sorted: {} }}",
                                q.search,
                                q.page,
                                q.page_size,
                                !q.sort.is_empty()
                            ));
                            current_page.set(GridPage {
                                rows: slice,
                                total,
                                page: q.page,
                                page_count: total.div_ceil(q.page_size.max(1)).max(1),
                                aggregates: Vec::new(),
                            });
                        },
                        Toolbar {
                            Search { aria_label: "Remote search" }
                            if is_loading {
                                span { style: "display: inline-flex; align-items: center; gap: 0.375rem; font-size: 0.75rem; color: var(--kit-fg-secondary);",
                                    Spinner {}
                                    "Loading remote page…"
                                }
                            }
                        }
                        Viewport {
                            Table {
                                Header {
                                    tr { role: "row",
                                        HeaderCell { column_key: Some("name".into()), sortable: true, "Name" }
                                        HeaderCell { column_key: Some("department".into()), sortable: true, "Department" }
                                        HeaderCell { column_key: Some("arr_k".into()), sortable: true, align: GridAlign::Right, "ARR ($k)" }
                                    }
                                }
                                RemoteBody {}
                            }
                        }
                        Pagination {}
                    }
                }
                pre { tabindex: "0", style: "margin-top: 0.75rem; padding: 0.625rem 0.75rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface); font-family: var(--kit-font-mono); font-size: 0.75rem; overflow-x: auto;",
                    "{last_query.read()}"
                }
            }
        }
    }
}

#[component]
fn RemoteBody() -> Element {
    let rows = use_data_grid_rows::<TeamMember>().page.read().rows.clone();
    rsx! {
        Body {
            for (i, m) in rows.into_iter().enumerate() {
                Row { key: "{m.id}", row_id: m.id.to_string(), index: i,
                    Cell { row_index: i, col_index: 0, "{m.name}" }
                    Cell { row_index: i, col_index: 1, "{m.department}" }
                    Cell { row_index: i, col_index: 2, align: GridAlign::Right, "${m.arr_k:.0}k" }
                }
            }
        }
    }
}
