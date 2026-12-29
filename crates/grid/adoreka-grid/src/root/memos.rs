//! Reactive filtering, pagination memos, and prop-sync helpers extracted from [`super::Root`].

use std::rc::Rc;

use adoreka_grid_core::{Combine, Filter, GridPage, Key, LocalProvider, QueryModel};
use dioxus::prelude::*;

use super::query::{build_grid_query, engine_columns};
use crate::column::{GridColumn, SortKeyFn, opt_fn_addr_eq};

pub(super) fn sync_rows_prop<T: PartialEq + 'static>(rows: &Rc<[T]>) -> Signal<Rc<[T]>> {
    let mut sig = use_signal(|| Rc::clone(rows));
    let changed = {
        let cur = sig.peek();
        !Rc::ptr_eq(&cur, rows) && cur.as_ref() != rows.as_ref()
    };
    if changed {
        sig.set(Rc::clone(rows));
    }
    sig
}

pub(super) fn sync_prop<T: Clone + PartialEq + 'static>(val: &T) -> Signal<T> {
    let mut sig = use_signal(|| val.clone());
    if *sig.peek() != *val {
        sig.set(val.clone());
    }
    sig
}

pub(super) fn sync_fn<T: 'static, R: 'static>(val: fn(&T) -> R) -> Signal<fn(&T) -> R> {
    let mut sig = use_signal(|| val);
    if !std::ptr::fn_addr_eq(*sig.peek(), val) {
        sig.set(val);
    }
    sig
}

type OptFn<T, R> = Option<fn(&T) -> R>;

pub(super) fn sync_opt_fn<T: 'static, R: 'static>(val: OptFn<T, R>) -> Signal<OptFn<T, R>> {
    let mut sig = use_signal(|| val);
    if !opt_fn_addr_eq(*sig.peek(), val) {
        sig.set(val);
    }
    sig
}

/// Tracks external prop changes without clobbering internal mutations on unrelated re-renders.
pub(super) fn sync_on_change<T: Clone + PartialEq + 'static>(val: &T, mut apply: impl FnMut(&T)) {
    let mut prev = use_signal(|| val.clone());
    if *prev.peek() != *val {
        prev.set(val.clone());
        apply(val);
    }
}

// Helper groups reactive signals cleanly to keep `Root` concise.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_filtered_indices_memo<T: Clone + PartialEq + 'static>(
    remote_mode: Signal<bool>,
    remote_sig: Signal<Option<GridPage<T>>>,
    cols_sig: Signal<Vec<GridColumn<T>>>,
    filters: Signal<Vec<Filter>>,
    filter_combine: Signal<Combine>,
    query_model: Memo<QueryModel>,
    extra_sorts: Signal<Vec<(Key, bool)>>,
    rows_sig: Signal<Rc<[T]>>,
    search_text: Signal<Option<SortKeyFn<T>>>,
) -> Memo<Rc<[usize]>> {
    use_memo(move || -> Rc<[usize]> {
        if *remote_mode.read() || remote_sig.read().is_some() {
            return Rc::from([]);
        }
        let cols = cols_sig.read();
        let q = build_grid_query(
            &cols,
            &filters.read(),
            *filter_combine.read(),
            &query_model.read(),
            &extra_sorts.read(),
        );
        let ecols = engine_columns(&cols);
        let idx = LocalProvider::new(Rc::clone(&rows_sig.read()), &ecols)
            .search_opt(*search_text.read())
            .filtered_indices(&q);
        Rc::from(idx)
    })
}

pub(super) fn build_page_memo<T: Clone + PartialEq + 'static>(
    remote_mode: Signal<bool>,
    remote_sig: Signal<Option<GridPage<T>>>,
    query_model: Memo<QueryModel>,
    cols_sig: Signal<Vec<GridColumn<T>>>,
    filtered_indices: Memo<Rc<[usize]>>,
    rows_sig: Signal<Rc<[T]>>,
) -> Memo<GridPage<T>> {
    use_memo(move || {
        if let Some(rp) = remote_sig.read().clone() {
            return rp;
        }
        let m = query_model.read();
        if *remote_mode.read() {
            return GridPage {
                rows: Vec::new(),
                total: 0,
                page: m.page,
                page_count: 1,
                aggregates: Vec::new(),
            };
        }
        let cols = cols_sig.read();
        let idx = filtered_indices.read();
        let ecols = engine_columns(&cols);
        let rows_rc = rows_sig.read();
        let aggs_req: Vec<(String, _)> =
            cols.iter().filter_map(|c| c.aggregate.map(|a| (c.key.to_string(), a))).collect();
        let aggregates =
            LocalProvider::new(Rc::clone(&rows_rc), &ecols).aggregates_for_indices(&idx, &aggs_req);
        let total = idx.len();
        let psize = m.page_size.max(1);
        let page_count = total.div_ceil(psize).max(1);
        let page = m.page.min(page_count.saturating_sub(1));
        let rows = idx
            .iter()
            .skip(page.saturating_mul(psize))
            .take(psize)
            .filter_map(|&i| rows_rc.get(i).cloned())
            .collect();
        GridPage { rows, total, page, page_count, aggregates }
    })
}
