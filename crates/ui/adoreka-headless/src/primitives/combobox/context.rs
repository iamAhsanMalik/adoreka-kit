//! Shared type-erased and typed contexts plus filter and keyboard helpers for `combobox`.

use std::any::Any;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, use_drop};

use crate::core::RovingState;

/// Case-insensitive substring matcher used by [`super::Root`] by default.
pub fn default_combobox_filter(query: &str, text: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || text.to_lowercase().contains(&q)
}

/// Extracts a human-readable label when `T` is `String` without adding trait bounds on `T`.
pub(crate) fn fallback_label<T: 'static>(val: &T) -> Option<String> {
    (val as &dyn Any).downcast_ref::<String>().cloned()
}

/// Type-erased UI context consumed by `Input`, `Popup`, and `Empty` for any `T`.
#[derive(Clone, Copy)]
pub(crate) struct ComboboxBaseCtx {
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub disabled: ReadSignal<bool>,
    pub query: Signal<String>,
    pub roving: RovingState,
    pub input_id: Signal<String>,
    pub popup_id: Signal<String>,
    pub matched: Signal<Vec<usize>>,
    pub pending_select: Signal<Option<usize>>,
}

impl ComboboxBaseCtx {
    /// Returns the DOM ID of the active option only while open and currently matched.
    pub fn active_option_id(self) -> Option<String> {
        if !(self.open)() {
            return None;
        }
        let idx = *self.roving.focused_index.read();
        if !self.matched.read().contains(&idx) {
            return None;
        }
        let pid = self.popup_id.read();
        Some(format!("{pid}-opt-{idx}"))
    }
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

/// Handles keyboard navigation, open/close, and Enter selection on [`super::Input`].
pub(super) fn handle_input_keydown(mut ctx: ComboboxBaseCtx, evt: &KeyboardEvent) {
    if (ctx.disabled)() {
        return;
    }
    let mut matches = ctx.matched.peek().clone();
    matches.sort_unstable();
    let cur = *ctx.roving.focused_index.peek();
    let is_open = (ctx.open)();
    match evt.key() {
        Key::Named(NamedKey::Escape) if is_open => {
            evt.prevent_default();
            ctx.set_open.call(false);
        }
        Key::Named(NamedKey::ArrowDown) => {
            evt.prevent_default();
            let target = if is_open {
                let pos = matches.iter().position(|&m| m == cur);
                pos.and_then(|p| matches.get((p + 1) % matches.len())).or_else(|| matches.first())
            } else {
                ctx.set_open.call(true);
                matches.first()
            };
            if let Some(&idx) = target {
                ctx.roving.set_focused(idx);
            }
        }
        Key::Named(NamedKey::ArrowUp) => {
            evt.prevent_default();
            let target = if is_open {
                let pos = matches.iter().position(|&m| m == cur);
                let next =
                    pos.filter(|&p| p > 0).map_or(matches.len().saturating_sub(1), |p| p - 1);
                matches.get(next)
            } else {
                ctx.set_open.call(true);
                matches.last()
            };
            if let Some(&idx) = target {
                ctx.roving.set_focused(idx);
            }
        }
        Key::Named(NamedKey::Home) if is_open => {
            evt.prevent_default();
            if let Some(&first) = matches.first() {
                ctx.roving.set_focused(first);
            }
        }
        Key::Named(NamedKey::End) if is_open => {
            evt.prevent_default();
            if let Some(&last) = matches.last() {
                ctx.roving.set_focused(last);
            }
        }
        Key::Named(NamedKey::Enter) if is_open => {
            evt.prevent_default();
            let target = if matches.contains(&cur) { Some(cur) } else { matches.first().copied() };
            ctx.pending_select.set(target);
        }
        _ => {}
    }
}

/// Per-item reactive selection context consumed by [`super::ItemIndicator`].
#[derive(Clone, Copy)]
pub(crate) struct ComboboxItemCtx {
    pub selected: Memo<bool>,
}

/// Typed value context consumed only by generic [`super::Item<T>`].
pub(crate) struct ComboboxValueCtx<T: Clone + PartialEq + 'static> {
    pub selected: Signal<Option<T>>,
    pub on_change: Callback<T>,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for ComboboxValueCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for ComboboxValueCtx<T> {}
