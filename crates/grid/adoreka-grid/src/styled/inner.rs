//! Internal rendering shell for [`super::DataGrid`].

use std::rc::Rc;

use adoreka_grid_core::Key;
use dioxus::prelude::*;

use super::row::{RowRenderConfig, render_grid_row};
use super::toolbar::{render_pagination, render_toolbar};
use crate::column::GridColumn;
use crate::context::{use_data_grid_context, use_data_grid_rows};
use crate::parts::{
    Body, Empty, Footer, Header, HeaderCell, Spinner, Table, TotalsRow, Viewport, VirtualBody,
};

const DEFAULT_PIN_COL_PX: f64 = 140.0;
const SELECT_COL_PX: f64 = 40.0;
const EXPAND_COL_PX: f64 = 40.0;

#[derive(Props, Clone)]
pub(super) struct DataGridInnerProps<T: Clone + PartialEq + 'static> {
    pub row_id: fn(&T) -> String,
    pub selectable: bool,
    pub loading: bool,
    pub virtualize: bool,
    pub row_height: f64,
    pub viewport_height: f64,
    pub show_search: bool,
    pub show_totals: bool,
    pub export_csv_filename: Option<&'static str>,
    pub on_cell_edit: Option<EventHandler<(String, Key, String)>>,
    pub on_row_click: Option<EventHandler<T>>,
    pub on_selection: Option<EventHandler<Vec<String>>>,
    pub empty: Option<Element>,
    pub loading_slot: Option<Element>,
    pub footer: Option<Element>,
    pub toolbar: Option<Element>,
    pub render_detail: Option<Callback<T, Element>>,
    pub search_placeholder: String,
    pub empty_message: String,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridInnerProps<T> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.row_id, other.row_id)
            && self.selectable == other.selectable
            && self.loading == other.loading
            && self.virtualize == other.virtualize
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.show_search == other.show_search
            && self.show_totals == other.show_totals
            && self.export_csv_filename == other.export_csv_filename
            && self.on_cell_edit == other.on_cell_edit
            && self.on_row_click == other.on_row_click
            && self.on_selection == other.on_selection
            && self.empty == other.empty
            && self.loading_slot == other.loading_slot
            && self.footer == other.footer
            && self.toolbar == other.toolbar
            && self.render_detail == other.render_detail
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
    }
}

#[component]
pub(super) fn DataGridInner<T: Clone + PartialEq + 'static>(
    props: DataGridInnerProps<T>,
) -> Element {
    let ctx = use_data_grid_context();
    let rows_ctx = use_data_grid_rows::<T>();
    let mut sel_initialized = use_signal(|| false);
    let mut on_selection = use_signal(|| props.on_selection);
    if *on_selection.peek() != props.on_selection {
        on_selection.set(props.on_selection);
    }
    use_effect(move || {
        let ids: Vec<String> = ctx.selection.read().iter().cloned().collect();
        if !*sel_initialized.peek() {
            sel_initialized.set(true);
            return;
        }
        if let Some(handler) = *on_selection.read() {
            handler.call(ids);
        }
    });

    let all_cols = rows_ctx.columns.read().clone();
    let visible_cols: Vec<GridColumn<T>> =
        all_cols.into_iter().filter(|c| !ctx.is_column_hidden(c.key.as_ref())).collect();
    let visible_keys: Vec<Key> = visible_cols.iter().map(|c| c.key.clone()).collect();
    let has_detail = props.render_detail.is_some();
    let leading_px = (if props.selectable { SELECT_COL_PX } else { 0.0 })
        + (if has_detail { EXPAND_COL_PX } else { 0.0 });
    let pinned_offsets: Vec<Option<f64>> = {
        let pinned = ctx.pinned_cols.read();
        let widths = ctx.col_widths.read();
        let mut offset = leading_px;
        visible_keys
            .iter()
            .map(|k| {
                if pinned.contains(k.as_ref()) {
                    let cur = offset;
                    offset += widths.get(k.as_ref()).copied().unwrap_or(DEFAULT_PIN_COL_PX);
                    Some(cur)
                } else {
                    None
                }
            })
            .collect()
    };
    let has_aggregates = props.show_totals && visible_cols.iter().any(|c| c.aggregate.is_some());
    let selected_count = ctx.selected_count();
    let leading_cells = usize::from(props.selectable) + usize::from(has_detail);
    let total_col_span = visible_cols.len() + leading_cells;
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let page_size = *ctx.page_size.read();
    let total = *ctx.total.read();
    let page_row_count = rows_ctx.page.read().rows.len();
    let has_toolbar = props.toolbar.is_some()
        || props.show_search
        || props.loading
        || !ctx.filters.read().is_empty()
        || props.export_csv_filename.is_some()
        || (props.selectable && selected_count > 0);

    let cfg = Rc::new(RowRenderConfig {
        cols: visible_cols.clone(),
        pinned_offsets: pinned_offsets.clone(),
        row_id: props.row_id,
        selectable: props.selectable,
        total_col_span,
        row_style: if props.virtualize {
            format!("height:{}px;", props.row_height)
        } else {
            String::new()
        },
        on_cell_edit: props.on_cell_edit,
        on_row_click: props.on_row_click,
        render_detail: props.render_detail,
    });
    // Zero-clone virtual rendering in local mode via shared `Rc<[T]>` + `Rc<[usize]>`.
    let rows_rc = Rc::clone(&rows_ctx.rows.read());
    let indices_rc = Rc::clone(&rows_ctx.filtered_indices.read());
    let page_start = page_idx.saturating_mul(page_size);
    let cfg_virt = Rc::clone(&cfg);
    let rows_ctx_virt = rows_ctx.clone();
    let render_virtual = move |row_idx: usize| -> Element {
        if let Some(&backing) = indices_rc.get(page_start.saturating_add(row_idx))
            && let Some(r) = rows_rc.get(backing)
        {
            return render_grid_row(ctx, &cfg_virt, r, row_idx);
        }
        let page = rows_ctx_virt.page.read();
        page.rows
            .get(row_idx)
            .map_or_else(|| rsx! {}, |r| render_grid_row(ctx, &cfg_virt, r, row_idx))
    };

    rsx! {
        if let Some(custom_toolbar) = props.toolbar {
            {custom_toolbar}
        } else if has_toolbar {
            {render_toolbar(&ctx, rows_ctx.clone(), props.show_search, props.selectable, selected_count, props.loading, props.export_csv_filename, props.search_placeholder)}
        }
        Viewport { max_height_px: props.virtualize.then_some(props.viewport_height),
            Table { extra_columns: usize::from(has_detail),
                {render_grid_header(ctx, &visible_cols, &pinned_offsets, has_detail, props.selectable)}
                {render_grid_body(&ctx, &rows_ctx, &cfg, page_row_count, props.loading, props.virtualize, props.row_height, props.viewport_height, total_col_span, props.loading_slot, props.empty, &props.empty_message, render_virtual)}
                if has_aggregates { Footer { TotalsRow { column_keys: visible_keys, leading_cells } } }
            }
        }
        if let Some(custom_footer) = props.footer {
            {custom_footer}
        } else {
            {render_pagination(ctx, page_idx, page_count, page_size, total)}
        }
    }
}

fn render_grid_header<T: Clone + PartialEq + 'static>(
    mut ctx: crate::context::DataGridContext,
    visible_cols: &[GridColumn<T>],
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
                for (ci, col) in visible_cols.iter().enumerate() {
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
                                sortable: col.is_sortable(),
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

// Body slot renderer forwards grid state, virtualization metrics, and optional slots together.
#[allow(clippy::too_many_arguments)]
fn render_grid_body<T: Clone + PartialEq + 'static>(
    ctx: &crate::context::DataGridContext,
    rows_ctx: &crate::context::DataGridRowsContext<T>,
    cfg: &Rc<RowRenderConfig<T>>,
    page_row_count: usize,
    loading: bool,
    virtualize: bool,
    row_height: f64,
    viewport_height: f64,
    total_col_span: usize,
    loading_slot: Option<Element>,
    empty: Option<Element>,
    empty_message: &str,
    render_virtual: impl Fn(usize) -> Element + 'static,
) -> Element {
    if page_row_count == 0 && loading {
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
    } else if page_row_count == 0 {
        rsx! {
            Body {
                if let Some(empty_el) = empty { Empty { col_span: total_col_span, {empty_el} } }
                else { Empty { col_span: total_col_span, "{empty_message}" } }
            }
        }
    } else if virtualize {
        rsx! {
            VirtualBody {
                row_count: page_row_count, row_height, viewport_height,
                col_span: total_col_span, render_row: Callback::new(render_virtual),
            }
        }
    } else {
        rsx! {
            Body {
                for (row_idx, r) in rows_ctx.page.read().rows.iter().enumerate() {
                    {render_grid_row(*ctx, cfg, r, row_idx)}
                }
            }
        }
    }
}
