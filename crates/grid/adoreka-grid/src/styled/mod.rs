//! Batteries-included [`DataGrid`] component built on the compound RSX parts.

mod chrome;
mod inner;
mod row;
mod toolbar;

use std::rc::Rc;

use adoreka_grid_core::{GridPage, GridQuery, Key};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity};
use crate::root::Root;
use inner::DataGridInner;

/// Props for the high-level [`DataGrid`] component.
#[derive(Props, Clone)]
pub struct DataGridProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` with O(1) pointer-equality fast path
    /// (prefer `use_memo`/`Signal` for large datasets) and value-equality fallback.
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
    pub on_cell_edit: Option<EventHandler<(String, Key, String)>>,
    /// Optional callback emitted when a data row is clicked.
    #[props(default)]
    pub on_row_click: Option<EventHandler<T>>,
    /// Optional callback emitted whenever the set of selected row IDs changes.
    #[props(default)]
    pub on_selection: Option<EventHandler<Vec<String>>>,
    /// Optional custom empty-state content replacing `empty_message`.
    #[props(default)]
    pub empty: Option<Element>,
    /// Optional custom loading-state content rendered when `loading` is `true` with 0 rows.
    #[props(default)]
    pub loading_slot: Option<Element>,
    /// Optional custom footer content replacing the default pagination footer.
    #[props(default)]
    pub footer: Option<Element>,
    /// Optional custom toolbar content rendered inside the grid toolbar area.
    #[props(default)]
    pub toolbar: Option<Element>,
    /// Optional master-detail row renderer enabling expandable detail panels.
    #[props(default)]
    pub render_detail: Option<Callback<T, Element>>,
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
        (Rc::ptr_eq(&self.rows, &other.rows) || self.rows.as_ref() == other.rows.as_ref())
            && self.columns == other.columns
            && std::ptr::fn_addr_eq(self.row_id, other.row_id)
            && crate::column::opt_fn_addr_eq(self.search_text, other.search_text)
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
            && self.on_row_click == other.on_row_click
            && self.on_selection == other.on_selection
            && self.empty == other.empty
            && self.loading_slot == other.loading_slot
            && self.footer == other.footer
            && self.toolbar == other.toolbar
            && self.render_detail == other.render_detail
            && self.search_placeholder == other.search_placeholder
            && self.empty_message == other.empty_message
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
    }
}

/// High-level accessible Data Grid built from headless compound parts with zero bundled CSS.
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
                on_row_click: props.on_row_click,
                on_selection: props.on_selection,
                empty: props.empty,
                loading_slot: props.loading_slot,
                footer: props.footer,
                toolbar: props.toolbar,
                render_detail: props.render_detail,
                search_placeholder: props.search_placeholder,
                empty_message: props.empty_message,
            }
        }
    }
}
