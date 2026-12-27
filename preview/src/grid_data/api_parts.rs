//! Compound parts and props reference tables for the Data Grid docs hub.

use dx_docs_kit::prelude::*;

/// All 19 compound RSX parts plus `Spinner`.
pub const GRID_PARTS: &[PartRow] = &[
    PartRow {
        name: "Root",
        role: "div",
        desc: "Owns reactive state, filters, sorts, layout persistence, and keyboard focus.",
    },
    PartRow {
        name: "Toolbar",
        role: "div[role=toolbar]",
        desc: "Accessible header bar for search, filters, badges, and export actions.",
    },
    PartRow {
        name: "Search",
        role: "input[type=search]",
        desc: "Global search input synced with DataGridContext::set_search.",
    },
    PartRow {
        name: "ColumnFilter",
        role: "input[type=text]",
        desc: "Per-column filter input bound to a FilterOp and column key.",
    },
    PartRow {
        name: "FilterChips",
        role: "div",
        desc: "Removable chips displaying active column filters and Clear all.",
    },
    PartRow {
        name: "ColumnChooser",
        role: "div[role=group]",
        desc: "Accessible checkbox group toggling column visibility inside DataGridContext.",
    },
    PartRow {
        name: "Viewport",
        role: "div",
        desc: "Scroll container feeding scroll_top into VirtualBody with overflow-anchor: none.",
    },
    PartRow {
        name: "Table",
        role: "table[role=grid]",
        desc: "WAI-ARIA grid handling Arrows, Home, End, and Space row selection.",
    },
    PartRow {
        name: "Header",
        role: "thead",
        desc: "Header section containing sortable columnheader rows.",
    },
    PartRow {
        name: "HeaderCell",
        role: "th[role=columnheader]",
        desc: "Sortable, pinnable header with aria-sort, Enter/Space, and Shift multi-sort.",
    },
    PartRow { name: "Body", role: "tbody", desc: "Standard table body for non-virtualized grids." },
    PartRow {
        name: "VirtualBody",
        role: "tbody",
        desc: "Spacer-windowed body mounting only visible viewport rows plus overscan.",
    },
    PartRow {
        name: "GroupHeader",
        role: "tr[role=row]",
        desc: "Collapsible group row with tabindex=0, Enter/Space, and aria-expanded.",
    },
    PartRow {
        name: "Row",
        role: "tr[role=row]",
        desc: "Data row emitting aria-rowindex, aria-selected, and data-selected.",
    },
    PartRow {
        name: "DetailRow",
        role: "tr[role=row]",
        desc: "Expandable master-detail row rendered when expanded_rows contains row_id.",
    },
    PartRow {
        name: "Cell",
        role: "td[role=gridcell]",
        desc: "Roving-tabindex grid cell with data-align and data-pinned state.",
    },
    PartRow {
        name: "EditableCell",
        role: "td[role=gridcell]",
        desc: "Inline editor: double-click/Enter to edit, Enter/blur commit, Escape cancel.",
    },
    PartRow {
        name: "Empty",
        role: "tr[role=row]",
        desc: "Spanning empty-state row when zero rows match the active query.",
    },
    PartRow {
        name: "Footer",
        role: "tfoot",
        desc: "Table footer section for summary and aggregate rows.",
    },
    PartRow {
        name: "TotalsRow",
        role: "tr[role=row]",
        desc: "Displays computed Sum, Avg, Min, Max, and Count aggregates.",
    },
    PartRow {
        name: "Pagination",
        role: "nav",
        desc: "Accessible page status and Prev/Next controls.",
    },
    PartRow {
        name: "Spinner",
        role: "span[role=status]",
        desc: "Indeterminate loading indicator with data-grid-spinner.",
    },
];

/// Props reference for `DataGrid` and `Root`.
pub const GRID_PROPS: &[PropRow] = &[
    PropRow {
        name: "rows",
        ty: "Rc<[T]>",
        default: "required",
        desc: "Backing dataset using O(1) pointer-equality diffing.",
    },
    PropRow {
        name: "columns",
        ty: "Vec<GridColumn<T>>",
        default: "required",
        desc: "Column definitions for rendering, sorting, filtering, aggregates, and editing.",
    },
    PropRow {
        name: "row_id",
        ty: "fn(&T) -> String",
        default: "required",
        desc: "Extracts a stable string identifier for selection and keys.",
    },
    PropRow {
        name: "page_size",
        ty: "usize",
        default: "25",
        desc: "Rows per page (clamped to at least 1).",
    },
    PropRow {
        name: "density",
        ty: "GridDensity",
        default: "Comfortable",
        desc: "Row spacing preset: Compact (32px), Comfortable (40px), Spacious (48px).",
    },
    PropRow {
        name: "selectable",
        ty: "bool",
        default: "false",
        desc: "Enables row selection checkboxes and aria-multiselectable=true.",
    },
    PropRow {
        name: "virtualize",
        ty: "bool",
        default: "false",
        desc: "Activates spacer-windowed VirtualBody rendering for large pages.",
    },
    PropRow {
        name: "row_height",
        ty: "f64",
        default: "40.0",
        desc: "Fixed row height in pixels used when virtualize is enabled.",
    },
    PropRow {
        name: "viewport_height",
        ty: "f64",
        default: "420.0",
        desc: "Scroll container height in pixels when virtualize is enabled.",
    },
    PropRow {
        name: "persist_key",
        ty: "Option<&'static str>",
        default: "None",
        desc: "Persists hidden, pinned, and resized column layout in localStorage.",
    },
    PropRow {
        name: "export_csv_filename",
        ty: "Option<&'static str>",
        default: "None",
        desc: "Shows Export CSV button exporting all filtered rows across all pages.",
    },
    PropRow {
        name: "show_totals",
        ty: "bool",
        default: "true",
        desc: "Renders Footer TotalsRow when any visible column defines an aggregate.",
    },
    PropRow {
        name: "on_cell_edit",
        ty: "Option<EventHandler<(String, Key, String)>>",
        default: "None",
        desc: "Fires (row_id, column_key, new_value) on inline edit commit; pairs with EditableCell::validate.",
    },
    PropRow {
        name: "on_row_click / on_selection",
        ty: "Option<EventHandler<T>> / Option<EventHandler<Vec<String>>>",
        default: "None",
        desc: "Callbacks invoked when a data row is clicked or when the selected row ID set changes.",
    },
    PropRow {
        name: "render_detail",
        ty: "Option<Callback<T, Element>>",
        default: "None",
        desc: "Enables expandable master-detail toggle buttons and DetailRow panels.",
    },
    PropRow {
        name: "empty / loading_slot",
        ty: "Option<Element>",
        default: "None",
        desc: "Custom empty-state or loading-state rows (loading with 0 rows never shows the empty message).",
    },
    PropRow {
        name: "toolbar / footer",
        ty: "Option<Element>",
        default: "None",
        desc: "Optional custom slots replacing the default toolbar or pagination footer.",
    },
    PropRow {
        name: "GridColumn::csv / Key",
        ty: "Option<fn(&T) -> String> / Cow<'static, str>",
        default: "None / dynamic",
        desc: "Custom CSV export formatter (preferred over sort_key/sort_num) and owned-or-borrowed column keys.",
    },
    PropRow {
        name: "search_text",
        ty: "Option<fn(&T) -> String>",
        default: "None",
        desc: "Enables global search input in the toolbar.",
    },
    PropRow {
        name: "remote_page",
        ty: "Option<GridPage<T>>",
        default: "None",
        desc: "Overrides local evaluation with a server-fetched page.",
    },
    PropRow {
        name: "on_query",
        ty: "Option<EventHandler<GridQuery>>",
        default: "None",
        desc: "Emits transport-agnostic GridQuery whenever search, filter, sort, or page changes.",
    },
];
