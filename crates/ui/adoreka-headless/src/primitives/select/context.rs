//! Shared type-erased and typed reactive contexts for `select` primitives.

use std::any::Any;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::RovingState;
use crate::core::dom::TimeoutGuard;

/// Extracts a human-readable label when `T` is `String` without adding trait bounds on `T`.
pub(crate) fn fallback_label<T: 'static>(val: &T) -> Option<String> {
    (val as &dyn Any).downcast_ref::<String>().cloned()
}

/// Type-erased UI state consumed by `Trigger`, `Value`, and `Popup` for any `T`.
#[derive(Clone, Copy)]
pub(crate) struct SelectBaseCtx {
    pub open: Memo<bool>,
    pub set_open: Callback<bool>,
    pub multiple: bool,
    pub disabled: ReadSignal<bool>,
    pub trigger_id: Signal<String>,
    pub trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub popup_id: Signal<String>,
    pub roving: RovingState,
    pub pending_focus: Signal<Option<bool>>,
    pub selected_labels: Signal<Vec<String>>,
    pub item_labels: Signal<Vec<(usize, String, bool)>>,
    pub typeahead: Signal<String>,
    pub typeahead_timer: CopyValue<Option<TimeoutGuard>>,
}

/// Per-item reactive selection context consumed by [`super::ItemIndicator`].
#[derive(Clone, Copy)]
pub(crate) struct SelectItemCtx {
    pub selected: Memo<bool>,
}

/// Typed value state consumed only by generic [`super::Item<T>`].
pub(crate) struct SelectValueCtx<T: Clone + PartialEq + 'static> {
    pub selected: Signal<Vec<T>>,
    pub is_controlled: Memo<bool>,
    pub multiple: bool,
    pub on_change: Callback<Vec<T>>,
}

// Manual Clone/Copy avoids an unnecessary T: Clone/Copy bound from #[derive(Clone, Copy)].
#[allow(clippy::expl_impl_clone_on_copy)]
impl<T: Clone + PartialEq + 'static> Clone for SelectValueCtx<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Clone + PartialEq + 'static> Copy for SelectValueCtx<T> {}

impl<T: Clone + PartialEq + 'static> SelectValueCtx<T> {
    pub fn is_selected(&self, val: &T) -> bool {
        self.selected.read().contains(val)
    }

    pub fn select_value(&mut self, base: &mut SelectBaseCtx, val: T, label: Option<String>) {
        let mut next = self.selected.read().clone();
        let mut next_labels = base.selected_labels.read().clone();
        let resolved_label = label.or_else(|| fallback_label(&val)).unwrap_or_default();

        if self.multiple {
            if let Some(pos) = next.iter().position(|v| v == &val) {
                next.remove(pos);
                if pos < next_labels.len() {
                    next_labels.remove(pos);
                }
            } else {
                next.push(val);
                next_labels.push(resolved_label);
            }
        } else {
            next = vec![val];
            next_labels = if resolved_label.is_empty() { Vec::new() } else { vec![resolved_label] };
            base.set_open.call(false);
            let mounted = base.trigger_mounted.try_peek().ok().and_then(|g| g.clone());
            let tid = base.trigger_id.peek().clone();
            crate::core::dom::focus_mounted(mounted, &tid);
        }
        if !*self.is_controlled.peek() {
            self.selected.set(next.clone());
            base.selected_labels.set(next_labels);
        }
        self.on_change.call(next);
    }
}
