//! Data Grid Page 1: Rich interactive `DataGrid` stage with all 5 aggregates & page-size picker.

use std::rc::Rc;

use adoreka_kit::data_grid::{Aggregate, DataGrid, GridAlign, GridColumn, GridDensity, Key};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::snippets::{GRID_HEADLESS_SNIPPET, GRID_STYLED_SNIPPET};
use crate::grid_data::{TeamMember, team_rows};

fn search_member(member: &TeamMember) -> String {
    format!("{} {} {} {}", member.name, member.role, member.department, member.status)
}

fn member_columns(agg: Aggregate) -> Vec<GridColumn<TeamMember>> {
    vec![
        GridColumn::new("id", "ID", |r: &TeamMember| {
            rsx! { code { style: "font-family: var(--kit-font-mono); font-size: 0.75rem;", "TM-{r.id:03}" } }
        })
        .sortable_num(|r| f64::from(r.id)),
        GridColumn::new("name", "Member", |r: &TeamMember| {
            let initials: String =
                r.name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();
            rsx! {
                div { style: "display: inline-flex; align-items: center; gap: 0.5rem;",
                    span {
                        style: "display: inline-flex; align-items: center; justify-content: center; width: 1.625rem; height: 1.625rem; flex-shrink: 0; border-radius: 999px; background: var(--grid-surface-hover, #ececef); border: 1px solid var(--grid-border, #d4d4d8); color: var(--grid-fg, #18181b); font-size: 0.6875rem; font-weight: 700;",
                        "{initials}"
                    }
                    span { "{r.name}" }
                }
            }
        })
        .sortable(|r| r.name.clone())
        .editable(|r| r.name.clone()),
        GridColumn::new("role", "Role", |r: &TeamMember| rsx! { "{r.role}" })
            .sortable(|r| r.role.clone()),
        GridColumn::new("department", "Department", |r: &TeamMember| rsx! { "{r.department}" })
            .sortable(|r| r.department.clone()),
        GridColumn::new("arr_k", "ARR ($k)", |r: &TeamMember| rsx! { "${r.arr_k:.0}k" })
            .sortable_num(|r| r.arr_k)
            .csv(|r| format!("{:.2}", r.arr_k * 1000.0))
            .aggregate(agg)
            .align(GridAlign::Right),
        GridColumn::new("status", "Status", |r: &TeamMember| {
            let (bg, fg) = match r.status.as_str() {
                "Active" => ("#ecfdf3", "#145339"),
                "Review" => ("#fef7ec", "#7c470c"),
                _ => ("#f1f1f4", "#3f3f46"),
            };
            rsx! {
                span {
                    style: "display: inline-block; padding: 0.125rem 0.5rem; border-radius: 999px; font-size: 0.6875rem; font-weight: 600; background: {bg}; color: {fg};",
                    "{r.status}"
                }
            }
        })
        .sortable(|r| r.status.clone())
        .align(GridAlign::Center),
    ]
}

/// Interactive Data Grid overview page with density, selection, 5 aggregates, and CSV export.
#[component]
pub fn DataGridPage() -> Element {
    let mut rows = use_signal(team_rows);
    let mut styled = use_signal(|| true);
    let selectable = use_signal(|| true);
    let details_on = use_signal(|| false);
    let loading_on = use_signal(|| false);
    let density_key = use_signal(|| "comfortable");
    let agg_key = use_signal(|| "sum");
    let page_size = use_signal(|| 4_usize);
    let mut last_edit = use_signal(|| Option::<String>::None);
    let mut clicked_row = use_signal(|| Option::<String>::None);

    let is_styled = *styled.read();
    let is_selectable = *selectable.read();
    let show_details = *details_on.read();
    let is_loading = *loading_on.read();
    let cur_density = *density_key.read();
    let cur_agg = *agg_key.read();
    let cur_ps = *page_size.read();
    let density = match cur_density {
        "compact" => GridDensity::Compact,
        "spacious" => GridDensity::Spacious,
        _ => GridDensity::Comfortable,
    };
    let agg = match cur_agg {
        "avg" => Aggregate::Avg,
        "min" => Aggregate::Min,
        "max" => Aggregate::Max,
        "count" => Aggregate::Count,
        _ => Aggregate::Sum,
    };

    let rows_rc: Rc<[TeamMember]> =
        if is_loading { Rc::from([]) } else { Rc::from(rows.read().clone()) };
    let columns = member_columns(agg);
    let edit_note = last_edit.read().clone();
    let click_note = clicked_row.read().clone();
    let detail_cb = show_details.then(|| {
        Callback::new(|m: TeamMember| {
            rsx! {
                div { style: "display: flex; flex-wrap: wrap; gap: 1rem; font-size: 0.8125rem; color: var(--grid-fg-muted);",
                    span { strong { style: "color: var(--grid-fg);", "{m.name}" } " ({m.role})" }
                    span { "Department: {m.department}" }
                    span { "Annual value: ${m.arr_k:.0}k" }
                    span { "Status: {m.status}" }
                }
            }
        })
    });

    rsx! {
        section { id: "grid-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Interactive (7 pages)",
                title: "Data Grid",
                description: "Headless-first virtualized Data Grid for Dioxus 0.8 with 21 compound RSX parts, rich custom cells, all 5 footer aggregates, inline editing, Shift+Click multi-sort, and full-dataset RFC 4180 CSV export.",
            }
        }
        section { id: "grid-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Interactive Team Grid (Double-click Member to edit · Shift+Click to multi-sort)",
                code: GRID_STYLED_SNIPPET,
                headless_code: Some(GRID_HEADLESS_SNIPPET),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(render_grid_toolbar(
                    density_key, agg_key, page_size, selectable, details_on, loading_on,
                    cur_density, cur_agg, cur_ps, is_selectable, show_details, is_loading,
                )),
                div { class: if is_styled { "adoreka-styled" } else { "" }, style: "width: 100%;",
                    DataGrid::<TeamMember> {
                        rows: rows_rc,
                        columns,
                        row_id: |r: &TeamMember| r.id.to_string(),
                        page_size: cur_ps,
                        density,
                        selectable: is_selectable,
                        loading: is_loading,
                        render_detail: detail_cb,
                        search_text: Some(search_member as fn(&TeamMember) -> String),
                        export_csv_filename: Some("adoreka-team.csv"),
                        on_row_click: move |m: TeamMember| {
                            clicked_row.set(Some(format!("Last clicked: {} ({})", m.name, m.department)));
                        },
                        on_cell_edit: move |(id, col, val): (String, Key, String)| {
                            if col.as_ref() == "name" {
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
                if let Some(note) = click_note {
                    p { class: "dx-grid-last-edit", "{note}" }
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

// Toolbar helper groups all interactive control signals for the overview Data Grid stage.
#[allow(clippy::too_many_arguments)]
fn render_grid_toolbar(
    mut density_key: Signal<&'static str>,
    mut agg_key: Signal<&'static str>,
    mut page_size: Signal<usize>,
    mut selectable: Signal<bool>,
    mut details_on: Signal<bool>,
    mut loading_on: Signal<bool>,
    cur_density: &'static str,
    cur_agg: &'static str,
    cur_ps: usize,
    is_selectable: bool,
    show_details: bool,
    is_loading: bool,
) -> Element {
    rsx! {
        DemoControlGroup { label: Some("Density"),
            DemoControlButton { active: cur_density == "compact", on_click: move |()| density_key.set("compact"), label: "Compact" }
            DemoControlButton { active: cur_density == "comfortable", on_click: move |()| density_key.set("comfortable"), label: "Comfortable" }
            DemoControlButton { active: cur_density == "spacious", on_click: move |()| density_key.set("spacious"), label: "Spacious" }
        }
        DemoControlGroup { label: Some("Aggregate"),
            DemoControlButton { active: cur_agg == "sum", on_click: move |()| agg_key.set("sum"), label: "Sum" }
            DemoControlButton { active: cur_agg == "avg", on_click: move |()| agg_key.set("avg"), label: "Avg" }
            DemoControlButton { active: cur_agg == "min", on_click: move |()| agg_key.set("min"), label: "Min" }
            DemoControlButton { active: cur_agg == "max", on_click: move |()| agg_key.set("max"), label: "Max" }
            DemoControlButton { active: cur_agg == "count", on_click: move |()| agg_key.set("count"), label: "Count" }
        }
        DemoControlGroup { label: Some("Page"),
            DemoControlButton { active: cur_ps == 4, on_click: move |()| page_size.set(4), label: "4" }
            DemoControlButton { active: cur_ps == 8, on_click: move |()| page_size.set(8), label: "8" }
        }
        DemoControlGroup { label: Some("Select"),
            DemoControlButton { active: is_selectable, on_click: move |()| selectable.set(true), label: "On" }
            DemoControlButton { active: !is_selectable, on_click: move |()| selectable.set(false), label: "Off" }
        }
        DemoControlGroup { label: Some("Details"),
            DemoControlButton { active: !show_details, on_click: move |()| details_on.set(false), label: "Off" }
            DemoControlButton { active: show_details, on_click: move |()| details_on.set(true), label: "On" }
        }
        DemoControlGroup { label: Some("State"),
            DemoControlButton { active: !is_loading, on_click: move |()| loading_on.set(false), label: "Data" }
            DemoControlButton { active: is_loading, on_click: move |()| loading_on.set(true), label: "Loading" }
        }
    }
}
