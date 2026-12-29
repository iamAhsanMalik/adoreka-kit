//! Non-generic chrome renderers shared by every `DataGrid<T>` instantiation.

use adoreka_grid_core::Key;
use dioxus::prelude::*;

use crate::column::GridAlign;
use crate::context::DataGridContext;
use crate::parts::{Body, Empty, Footer, Header, HeaderCell, Spinner, TotalsRow};

/// Computes sticky-left pixel offsets for visible pinned columns without monomorphizing `<T>`.
pub(super) fn compute_pinned_offsets(
    ctx: &DataGridContext,
    visible_keys: &[Key],
    leading_px: f64,
    default_col_px: f64,
) -> Vec<Option<f64>> {
    let pinned = ctx.pinned_cols.read();
    let widths = ctx.col_widths.read();
    let mut offset = leading_px;
    visible_keys
        .iter()
        .map(|k| {
            if pinned.contains(k.as_ref()) {
                let cur = offset;
                offset += widths.get(k.as_ref()).copied().unwrap_or(default_col_px);
                Some(cur)
            } else {
                None
            }
        })
        .collect()
}

/// Non-generic column header metadata extracted once per render to shrink `<T>` codegen.
pub(super) struct ColChrome {
    pub key: Key,
    pub label: Key,
    pub sortable: bool,
    pub align: GridAlign,
}

/// Renders the `<thead>` row with optional expand/select columns and sortable header cells.
pub(super) fn render_header_row(
    mut ctx: DataGridContext,
    cols: &[ColChrome],
    pinned_offsets: &[Option<f64>],
    has_detail: bool,
    selectable: bool,
) -> Element {
    rsx! {
        Header {
            tr { role: "row",
                if has_detail {
                    th { role: "columnheader", scope: "col", "data-slot": "data-grid-expand-cell", aria_label: "Expand row" }
                }
                if selectable {
                    th { role: "columnheader", scope: "col", "data-slot": "data-grid-select-cell",
                        input {
                            r#type: "checkbox",
                            aria_label: "Select all visible rows",
                            checked: ctx.all_visible_selected(),
                            onchange: move |_| ctx.toggle_visible_page(),
                        }
                    }
                }
                for (ci, col) in cols.iter().enumerate() {
                    {
                        let indicator = match ctx.sort_dir_for(col.key.as_ref()) {
                            Some(true) => " ↑",
                            Some(false) => " ↓",
                            None => "",
                        };
                        let pinned_left_px = pinned_offsets.get(ci).copied().flatten();
                        rsx! {
                            HeaderCell {
                                key: "{col.key}",
                                column_key: col.key.clone(),
                                sortable: col.sortable,
                                align: col.align,
                                pinned_left_px,
                                "{col.label}"
                                if !indicator.is_empty() {
                                    span { "aria-hidden": "true", "{indicator}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Renders the loading placeholder body when zero rows are present and `loading` is `true`.
pub(super) fn render_loading_body(total_col_span: usize, loading_slot: Option<Element>) -> Element {
    rsx! {
        Body {
            tr { role: "row", "data-slot": "data-grid-loading-row",
                td { role: "gridcell", colspan: "{total_col_span}",
                    if let Some(slot) = loading_slot { {slot} } else {
                        div { "data-slot": "data-grid-loading-content", Spinner {} span { "Loading..." } }
                    }
                }
            }
        }
    }
}

/// Renders the empty-state placeholder body when zero rows match the active query.
pub(super) fn render_empty_body(
    total_col_span: usize,
    empty: Option<Element>,
    empty_message: &str,
) -> Element {
    rsx! {
        Body {
            if let Some(empty_el) = empty { Empty { col_span: total_col_span, {empty_el} } }
            else { Empty { col_span: total_col_span, "{empty_message}" } }
        }
    }
}

/// Renders the footer totals row over the visible column keys.
pub(super) fn render_totals_footer(visible_keys: Vec<Key>, leading_cells: usize) -> Element {
    rsx! {
        Footer { TotalsRow { column_keys: visible_keys, leading_cells } }
    }
}
