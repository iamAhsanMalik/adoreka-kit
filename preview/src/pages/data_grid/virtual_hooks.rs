//! Data Grid Page 2: 10K-row virtualization stage and headless `use_data_grid` hook demo.

use std::rc::Rc;

use adoreka_kit::data_grid::{
    Aggregate, DataGrid, GridAlign, GridColumn, HeadlessGridConfig, use_data_grid,
};
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::grid_data::snippets::{
    HOOK_HEADLESS_SNIPPET, HOOK_STYLED_SNIPPET, VIRTUAL_HEADLESS_SNIPPET, VIRTUAL_STYLED_SNIPPET,
};
use crate::grid_data::{TeamMember, VirtualOrder, generate_orders, team_rows};

fn search_order(order: &VirtualOrder) -> String {
    format!("{} {} {} {}", order.order_code, order.customer, order.region, order.status)
}

fn order_columns() -> Vec<GridColumn<VirtualOrder>> {
    vec![
        GridColumn::new("order_code", "Order", |o: &VirtualOrder| rsx! { "{o.order_code}" })
            .sortable(|o| o.order_code.clone()),
        GridColumn::new("customer", "Customer", |o: &VirtualOrder| rsx! { "{o.customer}" })
            .sortable(|o| o.customer.clone()),
        GridColumn::new("region", "Region", |o: &VirtualOrder| rsx! { "{o.region}" })
            .sortable(|o| o.region.clone()),
        GridColumn::new("amount", "Amount", |o: &VirtualOrder| rsx! { "${o.amount:.0}" })
            .sortable_num(|o| o.amount)
            .aggregate(Aggregate::Sum)
            .align(GridAlign::Right),
        GridColumn::new("status", "Status", |o: &VirtualOrder| rsx! { "{o.status}" })
            .sortable(|o| o.status.clone())
            .align(GridAlign::Center),
    ]
}

/// Virtualization benchmark stage (1K / 5K / 10K rows) and `use_data_grid` card gallery page.
#[component]
pub fn DataGridVirtualPage() -> Element {
    let mut row_count = use_signal(|| 5_000usize);
    let mut styled_virtual = use_signal(|| true);
    let mut styled_hook = use_signal(|| true);

    let count = *row_count.read();
    let is_styled_virtual = *styled_virtual.read();
    let is_styled_hook = *styled_hook.read();
    let orders = use_memo(move || generate_orders(*row_count.read()));

    rsx! {
        section { id: "grid-scale-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Scale & Hooks",
                title: "Virtualization & Headless Hook",
                description: "Spacer-windowed row virtualization mounts only visible rows at 60fps, while use_data_grid lets you build 100% custom card or Kanban layouts with zero table DOM.",
            }
        }

        section { id: "grid-virtual", class: "dx-doc-section",
            PreviewWindow {
                title: "Virtualized Viewport (1K–10K rows)",
                code: VIRTUAL_STYLED_SNIPPET,
                headless_code: Some(VIRTUAL_HEADLESS_SNIPPET),
                styled: Some(is_styled_virtual),
                on_styled_change: Some(EventHandler::new(move |next| styled_virtual.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Rows"),
                        DemoControlButton { active: count == 1_000, on_click: move |()| row_count.set(1_000), label: "1,000" }
                        DemoControlButton { active: count == 5_000, on_click: move |()| row_count.set(5_000), label: "5,000" }
                        DemoControlButton { active: count == 10_000, on_click: move |()| row_count.set(10_000), label: "10,000" }
                    }
                }),
                div {
                    class: if is_styled_virtual { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    DataGrid::<VirtualOrder> {
                        rows: orders.read().clone(),
                        columns: order_columns(),
                        row_id: |o: &VirtualOrder| o.id.to_string(),
                        virtualize: true,
                        page_size: 10_000,
                        row_height: 40.0,
                        viewport_height: 320.0,
                        search_text: Some(search_order as fn(&VirtualOrder) -> String),
                    }
                }
            }
        }

        section { id: "grid-hook", class: "dx-doc-section",
            h2 { class: "dx-h2", "Custom Card Layout via use_data_grid" }
            p { class: "dx-p",
                "Reuse the exact same search, sort, aggregate, and pagination pipeline inside any bespoke markup without rendering a <table>."
            }
            PreviewWindow {
                title: "use_data_grid Card Gallery",
                code: HOOK_STYLED_SNIPPET,
                headless_code: Some(HOOK_HEADLESS_SNIPPET),
                styled: Some(is_styled_hook),
                on_styled_change: Some(EventHandler::new(move |next| styled_hook.set(next))),
                HookCardGallery { styled: is_styled_hook }
            }
        }
    }
}

#[component]
fn HookCardGallery(styled: bool) -> Element {
    let rows_rc: Rc<[TeamMember]> = use_hook(|| Rc::from(team_rows()));
    let ctrl = use_data_grid(
        HeadlessGridConfig::new(rows_rc, |r: &TeamMember| r.id.to_string())
            .search_text(|r: &TeamMember| format!("{} {} {}", r.name, r.role, r.department))
            .sort_key("name", |r: &TeamMember| r.name.clone())
            .sort_num("arr_k", |r: &TeamMember| r.arr_k)
            .page_size(4),
    );
    let mut ctrl_search = ctrl.clone();
    let mut ctrl_sort = ctrl.clone();
    let mut ctrl_prev = ctrl.clone();
    let mut ctrl_next = ctrl.clone();
    let page_rows = ctrl.page_rows();
    let page_idx = ctrl.page();
    let page_count = ctrl.page_count();
    let total = ctrl.total();
    let search_val = ctrl.search();

    rsx! {
        div {
            class: if styled { "adoreka-styled dx-grid-hook-demo" } else { "dx-grid-hook-demo" },
            style: "width: 100%;",
            div { class: "dx-grid-hook-toolbar",
                input {
                    r#type: "search",
                    class: "dx-grid-hook-search",
                    aria_label: "Filter team cards",
                    placeholder: "Search cards...",
                    value: "{search_val}",
                    oninput: move |e: FormEvent| ctrl_search.set_search(e.value()),
                }
                button {
                    r#type: "button",
                    class: "dx-grid-hook-btn",
                    onclick: move |_| ctrl_sort.toggle_sort("arr_k"),
                    match ctrl.sort_dir_for("arr_k") {
                        Some(true) => "Sort ARR ↑",
                        Some(false) => "Sort ARR ↓",
                        None => "Sort ARR",
                    }
                }
            }
            div { class: "dx-grid-hook-cards",
                for row in page_rows {
                    div { key: "{row.id}", class: "dx-grid-hook-card",
                        div { class: "dx-grid-hook-card-title", "{row.name}" }
                        div { class: "dx-grid-hook-card-meta", "{row.role} · {row.department}" }
                        div { class: "dx-grid-hook-card-meta", "ARR: ${row.arr_k:.0}k · {row.status}" }
                    }
                }
            }
            div { class: "dx-grid-hook-pager",
                span { class: "dx-grid-hook-card-meta", "Page {page_idx + 1} of {page_count} ({total} members)" }
                div { style: "display:flex;gap:0.5rem;",
                    button { r#type: "button", class: "dx-grid-hook-btn", disabled: page_idx == 0, onclick: move |_| ctrl_prev.prev_page(), "Prev" }
                    button { r#type: "button", class: "dx-grid-hook-btn", disabled: page_idx + 1 >= page_count, onclick: move |_| ctrl_next.next_page(), "Next" }
                }
            }
        }
    }
}
