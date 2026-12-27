//! Batteries-included [`DataGrid`] component built on the 19 compound RSX parts.

mod row;
mod toolbar;

use std::rc::Rc;

use adoreka_grid_core::{GridPage, GridQuery};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity};
use crate::context::{use_data_grid_context, use_data_grid_rows};
use crate::parts::{
    Body, Empty, Footer, Header, HeaderCell, Table, TotalsRow, Viewport, VirtualBody,
};
use crate::root::Root;
use row::{RowRenderConfig, render_grid_row};
use toolbar::{render_pagination, render_toolbar};

const DEFAULT_PIN_COL_PX: f64 = 140.0;
const SELECT_COL_PX: f64 = 40.0;

/// Props for the high-level [`DataGrid`] component.
#[derive(Props, Clone)]
pub struct DataGridProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` for O(1) pointer-equality change detection.
    pub rows: Rc<[T]>,
    /// Column definitions controlling rendering, sorting, filtering, aggregation, and editing.
    pub columns: Vec<GridColumn<T>>,
    /// Extracts a stable string identifier for each row.
    pub row_id: fn(&T) -> String,
    /// Rows per page (clamped ≥ 1).
    #[props(default = 25)]
    pub page_size: usize,
    /// Row spacing density preset.
    #[props(default)]
    pub density: GridDensity,
    /// Enable multi-row selection checkboxes.
    #[props(default = false)]
    pub selectable: bool,
    /// Shows loading spinner and sets `aria-busy="true"` while fetching remote data.
    #[props(default = false)]
    pub loading: bool,
    /// Enable fixed-height row virtualization for large pages.
    #[props(default = false)]
    pub virtualize: bool,
    /// Fixed row height in pixels when `virtualize` is enabled.
    #[props(default = 40.0)]
    pub row_height: f64,
    /// Scroll viewport height in pixels when `virtualize` is enabled.
    #[props(default = 420.0)]
    pub viewport_height: f64,
    /// Optional `localStorage` persistence key for hidden/pinned/resized column layout.
    #[props(default)]
    pub persist_key: Option<&'static str>,
    /// Optional CSV download filename; displays an `"Export CSV"` button exporting all filtered rows.
    #[props(default)]
    pub export_csv_filename: Option<&'static str>,
    /// Render footer aggregate totals row when any visible column defines an aggregate.
    #[props(default = true)]
    pub show_totals: bool,
    /// Optional callback emitted when an editable cell commits `(row_id, column_key, new_value)`.
    #[props(default)]
    pub on_cell_edit: Option<EventHandler<(String, &'static str, String)>>,
    /// Optional global search projection enabling the toolbar search input.
    #[props(default)]
    pub search_text: Option<fn(&T) -> String>,
    /// Placeholder text for the toolbar search input.
    #[props(default = "Search...".to_string())]
    pub search_placeholder: String,
    /// Message displayed when zero rows match.
    #[props(default = "No rows found.".to_string())]
    pub empty_message: String,
    /// Optional server-provided page override.
    #[props(default)]
    pub remote_page: Option<GridPage<T>>,
    /// Optional callback fired whenever the query changes in remote mode.
    #[props(default)]
    pub on_query: Option<EventHandler<GridQuery>>,
    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridProps<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.rows, &other.rows)
            && self.columns == other.columns
            && self.page_size == other.page_size
            && self.density == other.density
            && self.selectable == other.selectable
            && self.loading == other.loading
            && self.virtualize == other.virtualize
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.persist_key == other.persist_key
            && self.export_csv_filename == other.export_csv_filename
            && self.show_totals == other.show_totals
            && self.on_cell_edit == other.on_cell_edit
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
    }
}

/// High-level accessible Data Grid working headlessly or with opt-in `styled` CSS.
#[component]
pub fn DataGrid<T: Clone + PartialEq + 'static>(props: DataGridProps<T>) -> Element {
    let show_search = props.search_text.is_some();
    let row_id = props.row_id;

    rsx! {
        Root::<T> {
            rows: props.rows,
            columns: props.columns,
            row_id,
            page_size: props.page_size,
            density: props.density,
            selectable: props.selectable,
            loading: props.loading,
            persist_key: props.persist_key,
            search_text: props.search_text,
            remote_page: props.remote_page,
            on_query: props.on_query,
            attributes: props.attributes,
            DataGridInner::<T> {
                row_id,
                selectable: props.selectable,
                loading: props.loading,
                virtualize: props.virtualize,
                row_height: props.row_height,
                viewport_height: props.viewport_height,
                show_search,
                show_totals: props.show_totals,
                export_csv_filename: props.export_csv_filename,
                on_cell_edit: props.on_cell_edit,
                search_placeholder: props.search_placeholder,
                empty_message: props.empty_message,
            }
        }
    }
}

#[derive(Props, Clone)]
struct DataGridInnerProps<T: Clone + PartialEq + 'static> {
    row_id: fn(&T) -> String,
    selectable: bool,
    loading: bool,
    virtualize: bool,
    row_height: f64,
    viewport_height: f64,
    show_search: bool,
    show_totals: bool,
    export_csv_filename: Option<&'static str>,
    on_cell_edit: Option<EventHandler<(String, &'static str, String)>>,
    search_placeholder: String,
    empty_message: String,
}

impl<T: Clone + PartialEq + 'static> PartialEq for DataGridInnerProps<T> {
    fn eq(&self, other: &Self) -> bool {
        self.selectable == other.selectable
            && self.loading == other.loading
            && self.virtualize == other.virtualize
            && (self.row_height - other.row_height).abs() < f64::EPSILON
            && (self.viewport_height - other.viewport_height).abs() < f64::EPSILON
            && self.show_search == other.show_search
            && self.show_totals == other.show_totals
            && self.export_csv_filename == other.export_csv_filename
            && self.on_cell_edit == other.on_cell_edit
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
    }
}

#[component]
fn DataGridInner<T: Clone + PartialEq + 'static>(props: DataGridInnerProps<T>) -> Element {
    let mut ctx = use_data_grid_context();
    let rows_ctx = use_data_grid_rows::<T>();
    let all_cols = rows_ctx.columns.read().clone();
    let visible_cols: Vec<GridColumn<T>> =
        all_cols.into_iter().filter(|c| !ctx.is_column_hidden(c.key)).collect();
    let visible_keys: Vec<&'static str> = visible_cols.iter().map(|c| c.key).collect();
    let leading_px = if props.selectable { SELECT_COL_PX } else { 0.0 };
    let pinned_offsets: Vec<Option<f64>> = visible_keys
        .iter()
        .map(|k| ctx.pinned_left_offset(&visible_keys, k, DEFAULT_PIN_COL_PX, leading_px))
        .collect();
    let has_aggregates = props.show_totals && visible_cols.iter().any(|c| c.aggregate.is_some());
    let selected_count = ctx.selected_count();
    let total_col_span = visible_cols.len() + usize::from(props.selectable);
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let page_size = *ctx.page_size.read();
    let total = *ctx.total.read();
    let page_row_count = rows_ctx.page.read().rows.len();
    let has_toolbar = props.show_search
        || props.loading
        || !ctx.filters.read().is_empty()
        || props.export_csv_filename.is_some()
        || (props.selectable && selected_count > 0);

    let cfg = Rc::new(RowRenderConfig {
        cols: visible_cols.clone(),
        pinned_offsets: pinned_offsets.clone(),
        row_id: props.row_id,
        selectable: props.selectable,
        row_style: if props.virtualize {
            format!("height:{}px;", props.row_height)
        } else {
            String::new()
        },
        on_cell_edit: props.on_cell_edit,
    });
    // Zero-clone virtual rendering in local mode via shared `Rc<[T]>` + `Rc<[usize]>`.
    let rows_rc = Rc::clone(&rows_ctx.rows.read());
    let indices_rc = Rc::clone(&rows_ctx.filtered_indices.read());
    let page_start = page_idx * page_size;
    let cfg_virt = Rc::clone(&cfg);
    let rows_ctx_virt = rows_ctx.clone();
    let render_virtual = move |row_idx: usize| -> Element {
        if let Some(&backing) = indices_rc.get(page_start + row_idx)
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
        if has_toolbar {
            {render_toolbar(
                &ctx,
                rows_ctx.clone(),
                props.show_search,
                props.selectable,
                selected_count,
                props.loading,
                props.export_csv_filename,
                props.search_placeholder,
            )}
        }
        Viewport { max_height_px: props.virtualize.then_some(props.viewport_height),
            Table {
                Header {
                    tr { role: "row",
                        if props.selectable {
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
                                let indicator = match ctx.sort_dir_for(col.key) {
                                    Some(true) => " ↑",
                                    Some(false) => " ↓",
                                    None => "",
                                };
                                let pinned_left_px = pinned_offsets.get(ci).copied().flatten();
                                rsx! {
                                    HeaderCell {
                                        key: "{col.key}",
                                        column_key: col.key,
                                        sortable: col.is_sortable(),
                                        align: col.align,
                                        pinned_left_px,
                                        "{col.label}{indicator}"
                                    }
                                }
                            }
                        }
                    }
                }
                if page_row_count == 0 {
                    Body { Empty { col_span: total_col_span, "{props.empty_message}" } }
                } else if props.virtualize {
                    VirtualBody {
                        row_count: page_row_count,
                        row_height: props.row_height,
                        viewport_height: props.viewport_height,
                        col_span: total_col_span,
                        render_row: Callback::new(render_virtual),
                    }
                } else {
                    Body {
                        for (row_idx, r) in rows_ctx.page.read().rows.iter().enumerate() {
                            {render_grid_row(ctx, &cfg, r, row_idx)}
                        }
                    }
                }
                if has_aggregates {
                    Footer {
                        TotalsRow { column_keys: visible_keys, leading_cells: usize::from(props.selectable) }
                    }
                }
            }
        }
        {render_pagination(ctx, page_idx, page_count, page_size, total)}
    }
}
