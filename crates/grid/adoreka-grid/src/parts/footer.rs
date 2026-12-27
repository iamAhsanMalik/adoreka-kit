//! Footer, aggregate totals row, pagination bar, and indeterminate loading spinner.

use adoreka_grid_core::Key;
use dioxus::prelude::*;

use crate::context::use_data_grid_context;

/// Props for [`Footer`].
#[derive(Props, Clone, PartialEq)]
pub struct FooterProps {
    /// Additional HTML attributes applied to `<tfoot>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer rows (for example, [`TotalsRow`]).
    pub children: Element,
}

/// Table footer section (`<tfoot>`).
#[component]
pub fn Footer(props: FooterProps) -> Element {
    rsx! {
        tfoot {
            "data-slot": "data-grid-footer",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`TotalsRow`].
#[derive(Props, Clone, PartialEq)]
pub struct TotalsRowProps {
    /// Ordered visible column keys matching the table columns.
    pub column_keys: Vec<Key>,
    /// Leading empty cells (e.g. `1` when row selection checkboxes are enabled).
    #[props(default = 0)]
    pub leading_cells: usize,
    /// Additional HTML attributes applied to `<tr>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Footer row displaying computed column aggregates (`Sum`, `Avg`, `Min`, `Max`, `Count`).
#[component]
pub fn TotalsRow(props: TotalsRowProps) -> Element {
    let ctx = use_data_grid_context();

    rsx! {
        tr {
            role: "row",
            "data-slot": "data-grid-totals-row",
            ..props.attributes,
            for idx in 0..props.leading_cells {
                td { key: "lead-{idx}", role: "gridcell" }
            }
            for col_key in props.column_keys.iter() {
                {
                    let label = ctx
                        .aggregate_for(col_key.as_ref())
                        .map(|v| v.display())
                        .unwrap_or_default();
                    rsx! {
                        td {
                            key: "{col_key}",
                            role: "gridcell",
                            "data-slot": "data-grid-total-cell",
                            "{label}"
                        }
                    }
                }
            }
        }
    }
}

/// Props for [`Pagination`].
#[derive(Props, Clone, PartialEq)]
pub struct PaginationProps {
    /// Additional HTML attributes applied to `<nav>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom pagination controls; defaults to built-in status and Prev/Next buttons.
    #[props(default)]
    pub children: Element,
}

/// Accessible pagination navigation bar wired to [`crate::DataGridContext`].
#[component]
pub fn Pagination(props: PaginationProps) -> Element {
    let mut ctx = use_data_grid_context();
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let total = *ctx.total.read();

    rsx! {
        nav {
            aria_label: "Data grid pagination",
            "data-slot": "data-grid-pagination",
            ..props.attributes,
            if props.children != VNode::empty() {
                {props.children}
            } else {
                span {
                    "data-slot": "data-grid-pagination-status",
                    "Page {page_idx.saturating_add(1)} of {page_count} ({total} rows)"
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

/// Props for [`Spinner`].
#[derive(Props, Clone, PartialEq)]
pub struct SpinnerProps {
    /// Additional HTML attributes applied to the status element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Indeterminate loading indicator carrying `role="status"` and `data-grid-spinner`.
#[component]
pub fn Spinner(props: SpinnerProps) -> Element {
    rsx! {
        span {
            role: "status",
            "aria-label": "Loading",
            "data-grid-spinner": "true",
            ..props.attributes,
        }
    }
}
