//! Row rendering helper shared by static and virtualized [`super::DataGrid`] bodies.

use adoreka_grid_core::Key;
use dioxus::prelude::keyboard_types::{Key as KbdKey, NamedKey};
use dioxus::prelude::*;

use crate::column::GridColumn;
use crate::context::DataGridContext;
use crate::parts::{Cell, DetailRow, EditableCell, Row};

/// Configuration for rendering a single grid row without cloning off-viewport rows.
pub(super) struct RowRenderConfig<T: Clone + PartialEq + 'static> {
    pub cols: Vec<GridColumn<T>>,
    pub pinned_offsets: Vec<Option<f64>>,
    pub row_id: fn(&T) -> String,
    pub selectable: bool,
    pub total_col_span: usize,
    pub row_style: String,
    pub on_cell_edit: Option<EventHandler<(String, Key, String)>>,
    pub on_row_click: Option<EventHandler<T>>,
    pub render_detail: Option<Callback<T, Element>>,
}

/// Renders one `Row` with optional expand toggle, selection checkbox, editable cells, and detail row.
pub(super) fn render_grid_row<T: Clone + PartialEq + 'static>(
    mut ctx: DataGridContext,
    cfg: &RowRenderConfig<T>,
    row: &T,
    row_idx: usize,
) -> Element {
    let id = (cfg.row_id)(row);
    let id_sel = id.clone();
    let id_exp = id.clone();
    let id_detail = id.clone();
    let is_sel = ctx.is_selected(&id);
    let is_expanded = cfg.render_detail.is_some() && ctx.is_row_expanded(&id);
    let row_for_click = cfg.on_row_click.is_some().then(|| row.clone());
    let row_for_key = cfg.on_row_click.is_some().then(|| row.clone());
    let detail_el =
        if is_expanded { cfg.render_detail.map(|cb| cb.call(row.clone())) } else { None };
    let on_row_click = cfg.on_row_click;

    rsx! {
        Row {
            key: "{id}",
            style: "{cfg.row_style}",
            row_id: id.clone(),
            index: row_idx,
            onclick: move |_| {
                if let (Some(handler), Some(item)) = (on_row_click, row_for_click.clone()) {
                    handler.call(item);
                }
            },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == KbdKey::Named(NamedKey::Enter)
                    && let (Some(handler), Some(item)) = (on_row_click, row_for_key.clone())
                {
                    e.prevent_default();
                    handler.call(item);
                }
            },
            if cfg.render_detail.is_some() {
                td { role: "gridcell", "data-slot": "data-grid-expand-cell",
                    button {
                        r#type: "button",
                        "data-slot": "data-grid-expand-toggle",
                        "aria-expanded": if is_expanded { "true" } else { "false" },
                        "aria-label": if is_expanded { "Collapse row details" } else { "Expand row details" },
                        onclick: move |e: MouseEvent| {
                            e.stop_propagation();
                            ctx.toggle_row_expanded(&id_exp);
                        },
                        onkeydown: move |e: KeyboardEvent| {
                            if matches!(e.key(), KbdKey::Named(NamedKey::Enter)) {
                                e.stop_propagation();
                            }
                        },
                        if is_expanded { "▾" } else { "▸" }
                    }
                }
            }
            if cfg.selectable {
                td { role: "gridcell", "data-slot": "data-grid-select-cell",
                    input {
                        r#type: "checkbox",
                        aria_label: "Select row",
                        checked: is_sel,
                        onclick: move |e: MouseEvent| e.stop_propagation(),
                        onkeydown: move |e: KeyboardEvent| {
                            if matches!(e.key(), KbdKey::Character(ref ch) if ch == " ") {
                                e.stop_propagation();
                            }
                        },
                        onchange: move |_| ctx.toggle_row(&id_sel),
                    }
                }
            }
            for (col_idx, col) in cfg.cols.iter().enumerate() {
                {
                    let pinned_left_px = cfg.pinned_offsets.get(col_idx).copied().flatten();
                    let is_pinned = pinned_left_px.is_some();
                    if let (Some(seed_val), Some(commit)) =
                        (col.initial_edit_value(row), cfg.on_cell_edit)
                    {
                        rsx! {
                            EditableCell {
                                key: "{col.key}",
                                row_id: id.clone(),
                                column_key: col.key.clone(),
                                value: seed_val,
                                row_index: row_idx,
                                col_index: col_idx,
                                align: col.align,
                                pinned: is_pinned,
                                pinned_left_px,
                                on_commit: commit,
                                {col.render_cell(row)}
                            }
                        }
                    } else {
                        rsx! {
                            Cell {
                                key: "{col.key}",
                                row_index: row_idx,
                                col_index: col_idx,
                                align: col.align,
                                pinned: is_pinned,
                                pinned_left_px,
                                {col.render_cell(row)}
                            }
                        }
                    }
                }
            }
        }
        if let Some(content) = detail_el {
            DetailRow {
                key: "{id_detail}-detail",
                row_id: id_detail,
                col_span: cfg.total_col_span,
                {content}
            }
        }
    }
}
