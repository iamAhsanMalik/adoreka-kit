//! Top-level headless [`Root`] component providing reactive Data Grid state.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use adoreka_grid_core::{
    ColumnDef, DataProvider, Filter, FilterModel, FilterOp, GridLayout, GridPage, GridQuery,
    GridState, LocalProvider, MultiSort, QueryModel, Sort,
};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity};
use crate::context::{DataGridContext, DataGridRowsContext};
use crate::dom::{focus_kbd_cell_dom, load_layout, save_layout};

static NEXT_GRID_DOM_ID: AtomicUsize = AtomicUsize::new(1);

/// Converts [`GridColumn`] metadata into engine [`ColumnDef`] entries.
pub fn engine_columns<T: 'static>(cols: &[GridColumn<T>]) -> Vec<ColumnDef<T>> {
    cols.iter().map(GridColumn::to_column_def).collect()
}

/// Builds a transport-agnostic [`GridQuery`] from reactive grid state.
pub fn build_grid_query<T: 'static, S: std::hash::BuildHasher>(
    cols: &[GridColumn<T>],
    filters: &HashMap<&'static str, (FilterOp, String), S>,
    model: &QueryModel,
    extra_sorts: &[(&'static str, bool)],
) -> GridQuery {
    let mut filter_model = FilterModel::new();
    for (&key, (op, val)) in filters {
        filter_model = filter_model.with(Filter::new(key, op.clone(), val.clone()));
    }
    let mut sort = MultiSort::new();
    if let Some(primary) = model.sort.clone() {
        sort = sort.then(primary);
    }
    for &(key, asc) in extra_sorts {
        sort = sort.then(if asc { Sort::asc(key) } else { Sort::desc(key) });
    }
    let aggregates =
        cols.iter().filter_map(|c| c.aggregate.map(|a| (c.key.to_string(), a))).collect();
    GridQuery {
        search: model.search.clone(),
        filters: filter_model,
        sort,
        page: model.page,
        page_size: model.page_size,
        aggregates,
    }
}

/// Props for the top-level compound [`Root`] component.
#[derive(Props, Clone)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` for O(1) pointer-equality change detection.
    pub rows: Rc<[T]>,
    /// Column definitions controlling sorting, filtering, aggregation, editing, and rendering.
    pub columns: Vec<GridColumn<T>>,
    /// Extracts a stable string identifier for each row.
    pub row_id: fn(&T) -> String,
    /// Rows per page (clamped ≥ 1).
    #[props(default = 25)]
    pub page_size: usize,
    /// Initial vertical row density preset.
    #[props(default)]
    pub density: GridDensity,
    /// Enable multi-row selection (`aria-multiselectable="true"`).
    #[props(default = false)]
    pub selectable: ReadSignal<bool>,
    /// Optional global search projection per row.
    #[props(default)]
    pub search_text: Option<fn(&T) -> String>,
    /// Optional `localStorage` persistence key for hidden/pinned/resized column layout.
    #[props(default)]
    pub persist_key: Option<&'static str>,
    /// Optional server-provided page override for remote grids.
    #[props(default)]
    pub remote_page: Option<GridPage<T>>,
    /// Optional callback emitted whenever the query changes in remote mode.
    #[props(default)]
    pub on_query: Option<EventHandler<GridQuery>>,
    /// Additional HTML attributes applied to the root container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child compound elements (`Toolbar`, `Viewport`, `Table`, `Pagination`, etc.).
    pub children: Element,
}

impl<T: Clone + PartialEq + 'static> PartialEq for RootProps<T> {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.rows, &other.rows)
            && self.columns == other.columns
            && self.page_size == other.page_size
            && self.density == other.density
            && self.selectable == other.selectable
            && self.persist_key == other.persist_key
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
            && self.children == other.children
    }
}

/// Top-level headless Data Grid container providing [`DataGridContext`] and [`DataGridRowsContext`].
// Hook wiring for signals, memos, and unconditional effects keeps lifecycle order transparent.
#[allow(clippy::too_many_lines)]
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let page_size_init = props.page_size.max(1);
    let state = use_signal(move || GridState::new(page_size_init, false));
    let filters = use_signal(HashMap::<&'static str, (FilterOp, String)>::new);
    let extra_sorts = use_signal(Vec::<(&'static str, bool)>::new);
    let collapsed_groups = use_signal(HashSet::<String>::new);
    let scroll_top = use_signal(|| 0.0_f64);
    let density = use_signal(|| props.density);
    let focus_cell = use_signal(|| None::<(usize, usize)>);
    let kbd_nav = use_signal(|| false);

    let initial_layout = use_hook(|| props.persist_key.and_then(load_layout));
    let (init_hidden, init_pinned, init_widths) =
        restore_layout(&props.columns, initial_layout.as_ref());
    let hidden_cols = use_signal(move || init_hidden);
    let pinned_cols = use_signal(move || init_pinned);
    let col_widths = use_signal(move || init_widths);
    let grid_dom_id = use_signal(|| {
        let id = NEXT_GRID_DOM_ID.fetch_add(1, Ordering::Relaxed);
        format!("adoreka-grid-{id}")
    });

    let mut rows_sig = use_signal(|| Rc::clone(&props.rows));
    if !Rc::ptr_eq(&rows_sig.peek(), &props.rows) {
        rows_sig.set(Rc::clone(&props.rows));
    }
    let mut cols_sig = use_signal(|| props.columns.clone());
    if *cols_sig.peek() != props.columns {
        cols_sig.set(props.columns.clone());
    }
    let mut remote_sig = use_signal(|| props.remote_page.clone());
    if *remote_sig.peek() != props.remote_page {
        remote_sig.set(props.remote_page.clone());
    }

    let query_model = use_memo(move || state.read().model().clone());
    let remote_mode = props.on_query.is_some();
    let search_text = props.search_text;
    let page = use_memo(move || {
        if let Some(rp) = remote_sig.read().clone() {
            return rp;
        }
        if remote_mode {
            let m = query_model.read();
            return GridPage {
                rows: Vec::new(),
                total: 0,
                page: m.page,
                page_count: 1,
                aggregates: Vec::new(),
            };
        }
        let cols = cols_sig.read();
        let q = build_grid_query(&cols, &filters.read(), &query_model.read(), &extra_sorts.read());
        let ecols = engine_columns(&cols);
        LocalProvider::new(Rc::clone(&rows_sig.read()), &ecols).search_opt(search_text).query(&q)
    });

    let on_query = props.on_query;
    use_effect(move || {
        let Some(handler) = on_query else { return };
        let cols = cols_sig.read();
        handler.call(build_grid_query(
            &cols,
            &filters.read(),
            &query_model.read(),
            &extra_sorts.read(),
        ));
    });

    let persist_key = props.persist_key;
    let mut layout_ready = use_signal(|| false);
    use_effect(move || {
        let Some(pkey) = persist_key else { return };
        let snap =
            GridLayout::from_maps(&hidden_cols.read(), &pinned_cols.read(), &col_widths.read());
        if !*layout_ready.peek() {
            layout_ready.set(true);
            return;
        }
        save_layout(pkey, &snap);
    });

    use_effect(move || {
        if *kbd_nav.read() && focus_cell.read().is_some() {
            focus_kbd_cell_dom(&grid_dom_id.read());
        }
    });

    let row_id = props.row_id;
    let total = use_memo(move || page.read().total);
    let page_index = use_memo(move || page.read().page);
    let page_count = use_memo(move || page.read().page_count.max(1));
    let page_size = use_memo(move || query_model.read().page_size);
    let aggregates = use_memo(move || page.read().aggregates.clone());
    let data_col_count = use_memo(move || {
        let hidden = hidden_cols.read();
        cols_sig.read().iter().filter(|c| !hidden.contains(c.key)).count()
    });
    let visible_row_ids = use_memo(move || page.read().rows.iter().map(row_id).collect());

    use_context_provider(move || DataGridContext {
        state,
        filters,
        extra_sorts,
        hidden_cols,
        pinned_cols,
        col_widths,
        collapsed_groups,
        scroll_top,
        density,
        aggregates,
        total,
        page_index,
        page_count,
        page_size,
        data_col_count,
        selectable: props.selectable,
        visible_row_ids,
        focus_cell,
        kbd_nav,
        grid_dom_id,
    });
    use_context_provider(move || DataGridRowsContext {
        page,
        columns: cols_sig,
        rows: rows_sig,
        search_text,
    });

    let density_token = density.read().as_str();
    rsx! {
        div {
            "data-slot": "data-grid",
            "data-density": "{density_token}",
            ..props.attributes,
            {props.children}
        }
    }
}

fn restore_layout<T: 'static>(
    columns: &[GridColumn<T>],
    initial: Option<&GridLayout>,
) -> (HashSet<&'static str>, HashSet<&'static str>, HashMap<&'static str, f64>) {
    let mut hidden = HashSet::new();
    let mut pinned = HashSet::new();
    let mut widths = HashMap::new();
    for col in columns {
        if let Some(px) = col.width_px {
            widths.insert(col.key, px);
        }
        if let Some(lay) = initial {
            if lay.is_hidden(col.key) {
                hidden.insert(col.key);
            }
            if lay.is_pinned(col.key) {
                pinned.insert(col.key);
            }
            if let Some(px) = lay.width_of(col.key) {
                widths.insert(col.key, px);
            }
        }
    }
    (hidden, pinned, widths)
}
