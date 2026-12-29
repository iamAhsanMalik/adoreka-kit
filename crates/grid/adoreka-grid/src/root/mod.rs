//! Top-level headless [`Root`] component providing reactive Data Grid state.

mod memos;
mod query;

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use adoreka_grid_core::{Combine, Filter, GridLayout, GridPage, GridQuery, GridState, Key};
use dioxus::prelude::*;

use crate::column::{GridColumn, GridDensity};
use crate::context::{DataGridContext, DataGridRowsContext};
use crate::dom::{focus_kbd_cell_dom, load_layout, save_layout};

use memos::{
    build_filtered_indices_memo, build_page_memo, sync_fn, sync_on_change, sync_opt_fn, sync_prop,
    sync_rows_prop,
};
use query::restore_layout;
pub use query::{build_grid_query, engine_columns};

static NEXT_GRID_DOM_ID: AtomicUsize = AtomicUsize::new(1);

/// Props for the top-level compound [`Root`] component.
#[derive(Props, Clone)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Dataset rows wrapped in `Rc<[T]>` with O(1) pointer-equality fast path
    /// (prefer `use_memo`/`Signal` for large datasets) and value-equality fallback.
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
    /// Marks the grid busy (`aria-busy="true"`) while fetching remote data.
    #[props(default = false)]
    pub loading: ReadSignal<bool>,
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
        (Rc::ptr_eq(&self.rows, &other.rows) || self.rows.as_ref() == other.rows.as_ref())
            && self.columns == other.columns
            && std::ptr::fn_addr_eq(self.row_id, other.row_id)
            && crate::column::opt_fn_addr_eq(self.search_text, other.search_text)
            && self.page_size == other.page_size
            && self.density == other.density
            && self.selectable == other.selectable
            && self.loading == other.loading
            && self.persist_key == other.persist_key
            && self.remote_page == other.remote_page
            && self.on_query == other.on_query
            && self.attributes == other.attributes
            && self.children == other.children
    }
}

/// Top-level headless Data Grid container providing [`DataGridContext`] and [`DataGridRowsContext`].
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let page_size_init = props.page_size.max(1);
    let mut state = use_signal(move || GridState::new(page_size_init, false));
    sync_on_change(&page_size_init, |&sz| state.write().set_page_size(sz));
    let selection = use_signal(HashSet::<String>::new);
    let filters = use_signal(Vec::<Filter>::new);
    let filter_combine = use_signal(|| Combine::All);
    let extra_sorts = use_signal(Vec::<(Key, bool)>::new);
    let collapsed_groups = use_signal(HashSet::<String>::new);
    let expanded_rows = use_signal(HashSet::<String>::new);
    let scroll_top = use_signal(|| 0.0_f64);
    let mut density = use_signal(|| props.density);
    sync_on_change(&props.density, |&d| density.set(d));
    let focus_cell = use_signal(|| None::<(usize, usize)>);
    let kbd_nav = use_signal(|| false);

    let (hidden_cols, pinned_cols, col_widths) = init_layout_signals(&props);
    let grid_dom_id = use_signal(|| {
        let id = NEXT_GRID_DOM_ID.fetch_add(1, Ordering::Relaxed);
        format!("adoreka-grid-{id}")
    });

    let rows_sig = sync_rows_prop(&props.rows);
    let cols_sig = sync_prop(&props.columns);
    let remote_sig = sync_prop(&props.remote_page);
    let remote_mode_sig = sync_prop(&props.on_query.is_some());
    let search_text_sig = sync_opt_fn(props.search_text);
    let row_id_sig = sync_fn(props.row_id);
    let on_query_sig = sync_prop(&props.on_query);
    let persist_key_sig = sync_prop(&props.persist_key);

    let query_model = use_memo(move || state.read().model().clone());
    let filtered_indices = build_filtered_indices_memo(
        remote_mode_sig,
        remote_sig,
        cols_sig,
        filters,
        filter_combine,
        query_model,
        extra_sorts,
        rows_sig,
        search_text_sig,
    );
    let page = build_page_memo(
        remote_mode_sig,
        remote_sig,
        query_model,
        cols_sig,
        filtered_indices,
        rows_sig,
    );

    wire_effects(&RootEffects {
        on_query: on_query_sig,
        persist_key: persist_key_sig,
        cols_sig,
        filters,
        filter_combine,
        query_model,
        extra_sorts,
        hidden_cols,
        pinned_cols,
        col_widths,
        kbd_nav,
        focus_cell,
        grid_dom_id,
    });

    let search_text = props.search_text;
    let (total, page_index, page_count, page_size, aggregates, data_col_count, visible_row_ids) =
        build_summary_memos(page, query_model, hidden_cols, cols_sig, row_id_sig);

    use_context_provider(move || DataGridContext {
        state,
        selection,
        loading: props.loading,
        filters,
        filter_combine,
        extra_sorts,
        hidden_cols,
        pinned_cols,
        col_widths,
        collapsed_groups,
        expanded_rows,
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
        filtered_indices,
        search_text,
    });

    let density_token = density.read().as_str();
    let is_loading = (props.loading)();
    rsx! {
        div {
            "data-slot": "data-grid",
            "data-density": "{density_token}",
            "data-loading": is_loading.then_some("true"),
            "aria-busy": is_loading.then_some("true"),
            ..props.attributes,
            {props.children}
        }
    }
}

type LayoutSignals =
    (Signal<HashSet<Key>>, Signal<HashSet<Key>>, Signal<std::collections::HashMap<Key, f64>>);

fn init_layout_signals<T: Clone + PartialEq + 'static>(props: &RootProps<T>) -> LayoutSignals {
    let initial_layout = use_hook(|| props.persist_key.and_then(load_layout));
    let (init_hidden, init_pinned, init_widths) =
        restore_layout(&props.columns, initial_layout.as_ref());
    (
        use_signal(move || init_hidden),
        use_signal(move || init_pinned),
        use_signal(move || init_widths),
    )
}

type SummaryMemos = (
    Memo<usize>,
    Memo<usize>,
    Memo<usize>,
    Memo<usize>,
    Memo<Vec<(String, adoreka_grid_core::AggValue)>>,
    Memo<usize>,
    Memo<Vec<String>>,
);

fn build_summary_memos<T: Clone + PartialEq + 'static>(
    page: Memo<GridPage<T>>,
    query_model: Memo<adoreka_grid_core::QueryModel>,
    hidden_cols: Signal<HashSet<Key>>,
    cols_sig: Signal<Vec<GridColumn<T>>>,
    row_id: Signal<fn(&T) -> String>,
) -> SummaryMemos {
    let total = use_memo(move || page.read().total);
    let page_index = use_memo(move || page.read().page);
    let page_count = use_memo(move || page.read().page_count.max(1));
    let page_size = use_memo(move || query_model.read().page_size);
    let aggregates = use_memo(move || page.read().aggregates.clone());
    let data_col_count = use_memo(move || {
        let hidden = hidden_cols.read();
        cols_sig.read().iter().filter(|c| !hidden.contains(c.key.as_ref())).count()
    });
    let visible_row_ids = use_memo(move || {
        let rid = *row_id.read();
        page.read().rows.iter().map(rid).collect()
    });
    (total, page_index, page_count, page_size, aggregates, data_col_count, visible_row_ids)
}

struct RootEffects<T: Clone + PartialEq + 'static> {
    on_query: Signal<Option<EventHandler<GridQuery>>>,
    persist_key: Signal<Option<&'static str>>,
    cols_sig: Signal<Vec<GridColumn<T>>>,
    filters: Signal<Vec<Filter>>,
    filter_combine: Signal<Combine>,
    query_model: Memo<adoreka_grid_core::QueryModel>,
    extra_sorts: Signal<Vec<(Key, bool)>>,
    hidden_cols: Signal<HashSet<Key>>,
    pinned_cols: Signal<HashSet<Key>>,
    col_widths: Signal<std::collections::HashMap<Key, f64>>,
    kbd_nav: Signal<bool>,
    focus_cell: Signal<Option<(usize, usize)>>,
    grid_dom_id: Signal<String>,
}

fn wire_effects<T: Clone + PartialEq + 'static>(fx: &RootEffects<T>) {
    let on_query = fx.on_query;
    let cols_sig = fx.cols_sig;
    let filters = fx.filters;
    let filter_combine = fx.filter_combine;
    let query_model = fx.query_model;
    let extra_sorts = fx.extra_sorts;
    use_effect(move || {
        let Some(handler) = *on_query.read() else { return };
        let cols = cols_sig.read();
        handler.call(build_grid_query(
            &cols,
            &filters.read(),
            *filter_combine.read(),
            &query_model.read(),
            &extra_sorts.read(),
        ));
    });

    let persist_key = fx.persist_key;
    let hidden_cols = fx.hidden_cols;
    let pinned_cols = fx.pinned_cols;
    let col_widths = fx.col_widths;
    let mut layout_ready = use_signal(|| false);
    use_effect(move || {
        let Some(pkey) = *persist_key.read() else { return };
        let snap =
            GridLayout::from_maps(&hidden_cols.read(), &pinned_cols.read(), &col_widths.read());
        if !*layout_ready.peek() {
            layout_ready.set(true);
            return;
        }
        save_layout(pkey, &snap);
    });

    let kbd_nav = fx.kbd_nav;
    let focus_cell = fx.focus_cell;
    let grid_dom_id = fx.grid_dom_id;
    use_effect(move || {
        if *kbd_nav.read() && focus_cell.read().is_some() {
            focus_kbd_cell_dom(&grid_dom_id.read());
        }
    });
}
