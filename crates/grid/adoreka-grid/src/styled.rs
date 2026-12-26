//! Batteries-included [`DataGrid`] component built on the 19 compound RSX parts.

use std::rc::Rc;

use adoreka_grid_core::{GridPage, GridQuery};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity};
use crate::context::{use_data_grid_context, use_data_grid_rows};
use crate::dom::export_filtered_csv;
use crate::parts::{
    Body, Cell, EditableCell, Empty, FilterChips, Footer, Header, HeaderCell, Pagination, Row,
    Search, Table, Toolbar, TotalsRow, Viewport, VirtualBody,
};
use crate::root::Root;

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
            persist_key: props.persist_key,
            search_text: props.search_text,
            remote_page: props.remote_page,
            on_query: props.on_query,
            attributes: props.attributes,
            DataGridInner::<T> {
                row_id,
                selectable: props.selectable,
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

// Cohesive RSX template connecting toolbar, viewport, table header/body/footer, and pagination.
#[allow(clippy::too_many_lines)]
#[component]
fn DataGridInner<T: Clone + PartialEq + 'static>(props: DataGridInnerProps<T>) -> Element {
    let mut ctx = use_data_grid_context();
    let rows_ctx = use_data_grid_rows::<T>();
    let page_rows = rows_ctx.page.read().rows.clone();
    let all_cols = rows_ctx.columns.read().clone();
    let visible_cols: Vec<GridColumn<T>> =
        all_cols.iter().filter(|c| !ctx.is_column_hidden(c.key)).cloned().collect();
    let visible_keys: Vec<&'static str> = visible_cols.iter().map(|c| c.key).collect();
    let has_aggregates = props.show_totals && visible_cols.iter().any(|c| c.aggregate.is_some());
    let selected_count = ctx.selected_count();
    let total_col_span = visible_cols.len() + usize::from(props.selectable);
    let page_idx = *ctx.page_index.read();
    let page_count = *ctx.page_count.read();
    let total = *ctx.total.read();
    let has_toolbar = props.show_search
        || !ctx.filters.read().is_empty()
        || props.export_csv_filename.is_some()
        || (props.selectable && selected_count > 0);

    let render_row_at = {
        let rows = page_rows.clone();
        let cols = visible_cols.clone();
        let row_style = if props.virtualize {
            format!("height:{}px;", props.row_height)
        } else {
            String::new()
        };
        let row_id = props.row_id;
        let selectable = props.selectable;
        let on_cell_edit = props.on_cell_edit;
        move |row_idx: usize| -> Element {
            let Some(row) = rows.get(row_idx) else { return rsx! {} };
            let id = row_id(row);
            let id_cb = id.clone();
            let is_sel = ctx.is_selected(&id);
            rsx! {
                Row { key: "{id}", style: "{row_style}", row_id: id.clone(), index: row_idx,
                    if selectable {
                        td { role: "gridcell", "data-slot": "data-grid-select-cell",
                            input {
                                r#type: "checkbox",
                                aria_label: "Select row",
                                checked: is_sel,
                                onchange: move |_| ctx.toggle_row(&id_cb),
                            }
                        }
                    }
                    for (col_idx, col) in cols.iter().enumerate() {
                        if let (Some(seed_fn), Some(commit)) = (col.edit_seed, on_cell_edit) {
                            EditableCell {
                                key: "{col.key}",
                                row_id: id.clone(),
                                column_key: col.key,
                                value: seed_fn(row),
                                row_index: row_idx,
                                col_index: col_idx,
                                align: col.align,
                                pinned: ctx.is_column_pinned(col.key),
                                on_commit: commit,
                                {(col.render)(row)}
                            }
                        } else {
                            Cell {
                                key: "{col.key}",
                                row_index: row_idx,
                                col_index: col_idx,
                                align: col.align,
                                pinned: ctx.is_column_pinned(col.key),
                                {(col.render)(row)}
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        if has_toolbar {
            Toolbar {
                if props.show_search {
                    Search { placeholder: props.search_placeholder }
                }
                FilterChips {}
                div { "data-slot": "data-grid-toolbar-end",
                    if props.selectable && selected_count > 0 {
                        span { "data-slot": "data-grid-selection-badge", "{selected_count} selected" }
                    }
                    if let Some(fname) = props.export_csv_filename {
                        button {
                            r#type: "button",
                            "data-slot": "data-grid-export-btn",
                            onclick: move |_| export_filtered_csv(&ctx, &rows_ctx, fname),
                            "Export CSV"
                        }
                    }
                }
            }
        }
        Viewport { max_height_px: if props.virtualize { Some(props.viewport_height) } else { None },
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
                        for col in &visible_cols {
                            {
                                let indicator = match ctx.sort_dir_for(col.key) {
                                    Some(true) => " ↑",
                                    Some(false) => " ↓",
                                    None => "",
                                };
                                rsx! {
                                    HeaderCell {
                                        key: "{col.key}",
                                        column_key: col.key,
                                        sortable: col.is_sortable(),
                                        align: col.align,
                                        "{col.label}{indicator}"
                                    }
                                }
                            }
                        }
                    }
                }
                if page_rows.is_empty() {
                    Body {
                        Empty { col_span: total_col_span, "{props.empty_message}" }
                    }
                } else if props.virtualize {
                    VirtualBody {
                        row_count: page_rows.len(),
                        row_height: props.row_height,
                        viewport_height: props.viewport_height,
                        col_span: total_col_span,
                        render_row: Callback::new(render_row_at),
                    }
                } else {
                    Body {
                        for row_idx in 0..page_rows.len() {
                            {render_row_at(row_idx)}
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
        Pagination {
            span { "data-slot": "data-grid-pagination-status", "Page {page_idx + 1} of {page_count} ({total} rows)" }
            div { "data-slot": "data-grid-pagination-actions",
                button { r#type: "button", "data-slot": "data-grid-pagination-prev", disabled: page_idx == 0, onclick: move |_| ctx.prev_page(), "Previous" }
                button { r#type: "button", "data-slot": "data-grid-pagination-next", disabled: page_idx + 1 >= page_count, onclick: move |_| ctx.next_page(), "Next" }
            }
        }
    }
}
