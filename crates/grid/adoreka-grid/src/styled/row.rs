//! Row rendering helper shared by static and virtualized [`super::DataGrid`] bodies.

use dioxus::prelude::*;

use crate::column::GridColumn;
use crate::context::DataGridContext;
use crate::parts::{Cell, EditableCell, Row};

/// Configuration for rendering a single grid row without cloning off-viewport rows.
pub(super) struct RowRenderConfig<T: Clone + PartialEq + 'static> {
    pub cols: Vec<GridColumn<T>>,
    pub pinned_offsets: Vec<Option<f64>>,
    pub row_id: fn(&T) -> String,
    pub selectable: bool,
    pub row_style: String,
    pub on_cell_edit: Option<EventHandler<(String, &'static str, String)>>,
}

/// Renders one `Row` with optional selection checkbox, editable cells, and multi-pin offsets.
pub(super) fn render_grid_row<T: Clone + PartialEq + 'static>(
    mut ctx: DataGridContext,
    cfg: &RowRenderConfig<T>,
    row: &T,
    row_idx: usize,
) -> Element {
    let id = (cfg.row_id)(row);
    let id_cb = id.clone();
    let is_sel = ctx.is_selected(&id);
    rsx! {
        Row { key: "{id}", style: "{cfg.row_style}", row_id: id.clone(), index: row_idx,
            if cfg.selectable {
                td { role: "gridcell", "data-slot": "data-grid-select-cell",
                    input {
                        r#type: "checkbox",
                        aria_label: "Select row",
                        checked: is_sel,
                        onchange: move |_| ctx.toggle_row(&id_cb),
                    }
                }
            }
            for (col_idx, col) in cfg.cols.iter().enumerate() {
                {
                    let pinned_left_px = cfg.pinned_offsets.get(col_idx).copied().flatten();
                    let is_pinned = pinned_left_px.is_some();
                    if let (Some(seed_fn), Some(commit)) = (col.edit_seed, cfg.on_cell_edit) {
                        rsx! {
                            EditableCell {
                                key: "{col.key}",
                                row_id: id.clone(),
                                column_key: col.key,
                                value: seed_fn(row),
                                row_index: row_idx,
                                col_index: col_idx,
                                align: col.align,
                                pinned: is_pinned,
                                pinned_left_px,
                                on_commit: commit,
                                {(col.render)(row)}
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
                                {(col.render)(row)}
                            }
                        }
                    }
                }
            }
        }
    }
}
