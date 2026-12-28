//! Typeahead matching, timer reset, and explicit ID sync helpers for `select` primitives.

use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, use_drop};

use super::context::SelectBaseCtx;
use crate::core::dom;

/// Clears the buffered typeahead string and cancels any pending 500ms reset timer.
pub(super) fn reset_typeahead(mut base: SelectBaseCtx) {
    if let Ok(mut buf) = base.typeahead.try_write()
        && !buf.is_empty()
    {
        buf.clear();
    }
    if let Ok(mut timer) = base.typeahead_timer.try_write() {
        *timer = None;
    }
}

/// Processes a typed character for select typeahead (ignores leading Space, skips disabled items).
pub(super) fn handle_typeahead_char(mut base: SelectBaseCtx, ch: &str) {
    if ch == " " && base.typeahead.peek().is_empty() {
        return;
    }
    let ch_lower = ch.to_lowercase();
    let prefix = {
        let mut buf = base.typeahead.write();
        buf.push_str(&ch_lower);
        buf.clone()
    };
    let mut typeahead_sig = base.typeahead;
    let guard = dom::schedule_timeout(500, move || {
        if let Ok(mut buf) = typeahead_sig.try_write() {
            buf.clear();
        }
    });
    if let Ok(mut timer) = base.typeahead_timer.try_write() {
        *timer = guard;
    }
    let labels = base.item_labels.peek();
    let matched = find_enabled_match(&labels, &prefix);
    if let Some(target) = matched {
        base.roving.focus_index(target);
    } else if let Some(target) = find_enabled_match(&labels, &ch_lower) {
        *base.typeahead.write() = ch_lower;
        base.roving.focus_index(target);
    } else {
        base.typeahead.write().clear();
    }
}

fn find_enabled_match(labels: &[(usize, String, bool)], prefix: &str) -> Option<usize> {
    labels
        .iter()
        .filter(|(_, lbl, disabled)| !*disabled && lbl.starts_with(prefix))
        .min_by_key(|(idx, _, _)| *idx)
        .map(|(idx, _, _)| *idx)
}

/// Synchronizes a caller-supplied `id` attribute into `id_sig` and restores it on unmount.
pub(super) fn use_sync_explicit_id(mut id_sig: Signal<String>, attrs: &[Attribute]) {
    let custom_id = attrs.iter().rev().find_map(|a| {
        if a.name == "id"
            && a.namespace.is_none()
            && let AttributeValue::Text(s) = &a.value
            && !s.is_empty()
        {
            Some(s.clone())
        } else {
            None
        }
    });
    let orig_id = use_hook(|| id_sig.peek().clone());
    let orig_drop = orig_id.clone();
    use_effect(use_reactive!(|(custom_id,)| {
        let target = custom_id.as_deref().unwrap_or(orig_id.as_str());
        if id_sig.peek().as_str() != target {
            id_sig.set(target.to_owned());
        }
    }));
    use_drop(move || {
        if id_sig.try_peek().is_ok_and(|cur| cur.as_str() != orig_drop.as_str())
            && let Ok(mut id) = id_sig.try_write()
        {
            id.clone_from(&orig_drop);
        }
    });
}
