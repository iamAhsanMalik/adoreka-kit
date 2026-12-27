//! Toolbar and pagination helpers for the batteries-included [`super::DataGrid`].

use dioxus::prelude::*;

use crate::context::{DataGridContext, DataGridRowsContext};
use crate::dom::export_filtered_csv;
use crate::parts::{FilterChips, Pagination, Search, Spinner, Toolbar};

/// Renders the optional toolbar containing search, filter chips, spinner, selection count, and CSV export.
pub(super) fn render_toolbar<T: Clone + PartialEq + 'static>(
    ctx: &DataGridContext,
    rows_ctx: DataGridRowsContext<T>,
    show_search: bool,
    selectable: bool,
    selected_count: usize,
    loading: bool,
    export_csv_filename: Option<&'static str>,
    search_placeholder: String,
) -> Element {
    let ctx_export = *ctx;
    rsx! {
        Toolbar {
            if show_search {
                Search { placeholder: search_placeholder }
            }
            FilterChips {}
            div { "data-slot": "data-grid-toolbar-end",
                if loading {
                    Spinner {}
                }
                if selectable && selected_count > 0 {
                    span { "data-slot": "data-grid-selection-badge", "{selected_count} selected" }
                }
                if let Some(fname) = export_csv_filename {
                    button {
                        r#type: "button",
                        "data-slot": "data-grid-export-btn",
                        onclick: move |_| export_filtered_csv(&ctx_export, &rows_ctx, fname),
                        "Export CSV"
                    }
                }
            }
        }
    }
}

/// Renders the pagination footer bar with page-size selector and Prev/Next controls.
pub(super) fn render_pagination(
    mut ctx: DataGridContext,
    page_idx: usize,
    page_count: usize,
    page_size: usize,
    total: usize,
) -> Element {
    let mut sizes = vec![10usize, 25, 50, 100];
    if !sizes.contains(&page_size) {
        sizes.push(page_size);
        sizes.sort_unstable();
    }
    rsx! {
        Pagination {
            span {
                "data-slot": "data-grid-pagination-status",
                "Page {page_idx.saturating_add(1)} of {page_count} ({total} rows)"
            }
            div { "data-slot": "data-grid-pagination-actions",
                select {
                    aria_label: "Rows per page",
                    "data-slot": "data-grid-page-size",
                    value: "{page_size}",
                    onchange: move |e: FormEvent| {
                        if let Ok(next) = e.value().parse::<usize>() {
                            ctx.set_page_size(next);
                        }
                    },
                    for sz in sizes {
                        option { key: "{sz}", value: "{sz}", selected: sz == page_size, "{sz} / page" }
                    }
                }
                button {
                    r#type: "button",
                    "data-slot": "data-grid-pagination-prev",
                    disabled: page_idx == 0,
                    onclick: move |_| ctx.prev_page(),
                    "Previous"
                }
                button {
                    r#type: "button",
                    "data-slot": "data-grid-pagination-next",
                    disabled: page_idx.saturating_add(1) >= page_count,
                    onclick: move |_| ctx.next_page(),
                    "Next"
                }
            }
        }
    }
}
