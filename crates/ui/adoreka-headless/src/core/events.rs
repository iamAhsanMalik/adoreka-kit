//! Base UI-compatible cancelable change event details and presence-flag helpers.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::data_flag;

/// Cancelable event metadata passed to `on_*_change` callbacks across all primitives.
///
/// Backed by `Rc<Cell<bool>>` so calling [`Self::cancel`] inside a Dioxus `Callback`
/// (which receives arguments by value) is synchronously observed by [`Self::is_canceled`].
#[derive(Clone, Debug)]
pub struct ChangeEventDetails<R: Copy + PartialEq + 'static> {
    /// Semantic reason for the requested state transition.
    pub reason: R,
    canceled: Rc<Cell<bool>>,
}

impl<R: Copy + PartialEq + 'static> ChangeEventDetails<R> {
    /// Creates a new non-canceled event details handle for `reason`.
    #[must_use]
    pub fn new(reason: R) -> Self {
        Self { reason, canceled: Rc::new(Cell::new(false)) }
    }

    /// Cancels the pending internal state update (mirrors Base UI `eventDetails.cancel()`).
    pub fn cancel(&self) {
        self.canceled.set(true);
    }

    /// Returns `true` if a listener invoked [`Self::cancel`].
    #[must_use]
    pub fn is_canceled(&self) -> bool {
        self.canceled.get()
    }
}

impl<R: Copy + PartialEq + 'static> PartialEq for ChangeEventDetails<R> {
    fn eq(&self, other: &Self) -> bool {
        self.reason == other.reason && self.is_canceled() == other.is_canceled()
    }
}

/// Appends a presence-only HTML `data-*` attribute when `active` is `true`.
#[inline]
pub fn push_flag_attr(attrs: &mut Vec<Attribute>, name: &'static str, active: bool) {
    if let Some(val) = data_flag(active) {
        attrs.push(Attribute::new(name, val, None, false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum DummyReason {
        TriggerPress,
    }

    #[test]
    fn cancel_propagates_across_clones() {
        let details = ChangeEventDetails::new(DummyReason::TriggerPress);
        let cloned = details.clone();
        assert!(!details.is_canceled());
        cloned.cancel();
        assert!(details.is_canceled());
    }
}
