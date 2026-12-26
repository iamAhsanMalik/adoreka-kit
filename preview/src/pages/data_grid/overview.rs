//! Data Grid Page 1: Interactive high-level `DataGrid` stage with `[Headless | Styled]` toggle.

use std::rc::Rc;

use adoreka_kit::data_grid::{Aggregate, DataGrid, GridAlign, GridColumn, GridDensity};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::snippets::{GRID_HEADLESS_SNIPPET, GRID_STYLED_SNIPPET};
use crate::grid_data::{TeamMember, team_rows};

fn search_member(member: &TeamMember) -> String {
    format!("{} {} {} {}", member.name, member.role, member.department, member.status)
}

fn member_columns() -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("name", "Name", |r: &TeamMember| rsx! { "{r.name}" })
            .sortable(|r| r.name.clone())
            .editable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &TeamMember| rsx! { "{r.role}" })
            .sortable(|r| r.role.clone()),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" })
            .sortable(|r| r.department.clone()),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .sortable_num(|r| r.arr_k)
            .aggregate(Aggregate::Sum)
            .align(GridAlign::Right),
        GridColumn::new("status", "Status", |r: &TeamMember| rsx! { "{r.status}" })
            .sortable(|r| r.status.clone())
            .align(GridAlign::Center),
    ]
}

/// Interactive Data Grid overview page with density, selection, inline edit, and CSV export.
#[component]
pub fn DataGridPage() -> Element {
    let mut rows = use_signal(team_rows);
    let mut styled = use_signal(|| true);
    let mut selectable = use_signal(|| true);
    let mut density_key = use_signal(|| "comfortable");
    let mut last_edit = use_signal(|| Option::<String>::None);

    let is_styled = *styled.read();
    let is_selectable = *selectable.read();
    let cur_density = *density_key.read();
    let density = match cur_density {
        "compact" => GridDensity::Compact,
        "spacious" => GridDensity::Spacious,
        _ => GridDensity::Comfortable,
    };

    let rows_rc: Rc<[TeamMember]> = Rc::from(rows.read().clone());
    let columns = member_columns();
    let edit_note = last_edit.read().clone();

    rsx! {
        section { id: "grid-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Interactive",
                title: "Data Grid",
                description: "Headless-first virtualized Data Grid for Dioxus 0.8 with 19 compound RSX parts, roving-tabindex ARIA, inline editing, footer aggregates, and full-dataset RFC 4180 CSV export.",
            }
        }

        section { id: "grid-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Interactive Team Grid (Double-click Name to edit)",
                code: GRID_STYLED_SNIPPET,
                headless_code: Some(GRID_HEADLESS_SNIPPET),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Density"),
                        DemoControlButton { active: cur_density == "compact", on_click: move |()| density_key.set("compact"), label: "Compact" }
                        DemoControlButton { active: cur_density == "comfortable", on_click: move |()| density_key.set("comfortable"), label: "Comfortable" }
                        DemoControlButton { active: cur_density == "spacious", on_click: move |()| density_key.set("spacious"), label: "Spacious" }
                    }
                    DemoControlGroup {
                        label: Some("Select"),
                        DemoControlButton { active: is_selectable, on_click: move |()| selectable.set(true), label: "On" }
                        DemoControlButton { active: !is_selectable, on_click: move |()| selectable.set(false), label: "Off" }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    DataGrid::<TeamMember> {
                        rows: rows_rc,
                        columns,
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: 4,
                        density,
                        selectable: is_selectable,
                        search_text: Some(search_member as fn(&TeamMember) -> String),
                        export_csv_filename: Some("adoreka-team.csv"),
                        on_cell_edit: move |(id, col, val): (String, &'static str, String)| {
                            if col == "name" {
                                let trimmed = val.trim().to_string();
                                if !trimmed.is_empty() {
                                    rows.with_mut(|list| {
                                        if let Some(item) = list.iter_mut().find(|r| r.id.to_string() == id) {
                                            item.name.clone_from(&trimmed);
                                        }
                                    });
                                    last_edit.set(Some(format!("Row #{id} updated to \"{trimmed}\"")));
                                }
                            }
                        },
                    }
                }
                if let Some(note) = edit_note {
                    p { class: "dx-grid-last-edit", "data-grid-last-edit": "", "{note}" }
                }
            }
        }

        section { id: "grid-highlights", class: "dx-doc-section",
            Callout {
                kind: CalloutKind::Tip,
                title: "Zero document::eval & Full-Dataset CSV Export",
                "Column layout persistence, roving keyboard DOM focus, and Blob CSV downloads use typed wasm32 web_sys APIs directly. Clicking Export CSV exports every row matching the active search, filters, and sort across all pages."
            }
        }
    }
}
