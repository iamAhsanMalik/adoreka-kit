//! Roving-tabindex keyboard navigation math and DOM focus state shared across composite widgets.

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::dom;
use crate::core::hooks::use_unique_id;

/// Axis orientation for roving focus and ARIA `aria-orientation` attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Left/right arrow navigation (`"horizontal"`).
    #[default]
    Horizontal,
    /// Up/down arrow navigation (`"vertical"`).
    Vertical,
}

impl Orientation {
    /// Returns the ARIA / `data-orientation` string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Computes the next focused index inside a composite widget of length `count`.
///
/// Wraps around edges when `roving_loop` is `true`, otherwise clamps to `0..count`.
pub const fn roving_next_index(
    current: usize,
    count: usize,
    delta: isize,
    roving_loop: bool,
) -> usize {
    if count == 0 {
        return 0;
    }
    let last = count - 1;
    let cur = if current > last { last } else { current };
    if delta > 0 {
        if cur == last { if roving_loop { 0 } else { last } } else { cur + 1 }
    } else if delta < 0 {
        if cur == 0 { if roving_loop { last } else { 0 } } else { cur - 1 }
    } else {
        cur
    }
}

/// Returns the first enabled index in `disabled`, or `0` when all items are disabled or empty.
pub fn roving_first_enabled(disabled: &[bool]) -> usize {
    disabled.iter().position(|&d| !d).unwrap_or(0)
}

/// Returns the last enabled index in `disabled`, or `0` when all items are disabled or empty.
pub fn roving_last_enabled(disabled: &[bool]) -> usize {
    disabled.iter().rposition(|&d| !d).unwrap_or(0)
}

/// Computes the next enabled index skipping disabled entries.
///
/// Wraps when `roving_loop` is `true`; otherwise stops at the nearest enabled boundary.
pub fn roving_next_enabled(
    current: usize,
    disabled: &[bool],
    delta: isize,
    roving_loop: bool,
) -> usize {
    let count = disabled.len();
    if count == 0 {
        return 0;
    }
    let cur = current.min(count - 1);
    let mut candidate = cur;
    for _ in 0..count {
        let next = roving_next_index(candidate, count, delta, roving_loop);
        if next == candidate {
            return cur;
        }
        candidate = next;
        if disabled.get(candidate).copied() == Some(false) {
            return candidate;
        }
    }
    cur
}

fn next_enabled_entry(
    current: usize,
    items: &[RovingEntry],
    delta: isize,
    roving_loop: bool,
) -> usize {
    let count = items.len();
    if count == 0 {
        return current;
    }
    let cur = current.min(count - 1);
    let mut candidate = cur;
    for _ in 0..count {
        let next = roving_next_index(candidate, count, delta, roving_loop);
        if next == candidate {
            return cur;
        }
        candidate = next;
        if items.get(candidate).is_some_and(|e| !e.disabled) {
            return candidate;
        }
    }
    cur
}

#[derive(Clone)]
struct RovingEntry {
    id: String,
    disabled: bool,
    mounted: Option<Rc<MountedData>>,
}

impl PartialEq for RovingEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.disabled == other.disabled
    }
}

/// Reactive roving-tabindex registry tracking item DOM IDs, disabled state, and active focus.
#[derive(Clone, Copy)]
pub struct RovingState {
    base_id: Signal<String>,
    /// Currently active roving tab-stop index.
    pub focused_index: Signal<usize>,
    items: Signal<Vec<RovingEntry>>,
    tabbable_when_empty: bool,
}

/// Creates a [`RovingState`] rooted at `initial_index`.
pub fn use_roving_state(initial_index: usize) -> RovingState {
    let base_id = use_unique_id();
    let focused_index = use_signal(|| initial_index);
    let items = use_signal(Vec::new);
    RovingState { base_id, focused_index, items, tabbable_when_empty: false }
}

impl RovingState {
    /// Returns a deterministic DOM element ID for item `index`.
    pub fn item_id(self, index: usize) -> String {
        let base = self.base_id.read();
        format!("{base}-item-{index}")
    }

    /// Allows enabled items to stay tabbable when no valid focused stop exists.
    #[must_use]
    pub const fn with_tabbable_when_empty(mut self, enabled: bool) -> Self {
        self.tabbable_when_empty = enabled;
        self
    }

    /// Registers or reactively updates item `index` and cleans up its slot on unmount.
    pub fn register(mut self, index: usize, id: String, disabled: bool) {
        let mut last_reg = use_hook(|| CopyValue::new(None::<(usize, String)>));
        use_effect(use_reactive!(|(index, id, disabled)| {
            last_reg.set(Some((index, id.clone())));
            let needs_update = self
                .items
                .peek()
                .get(index)
                .is_none_or(|cur| cur.id != id || cur.disabled != disabled);
            if needs_update {
                let mut list = self.items.write();
                if list.len() <= index {
                    list.resize_with(index + 1, || RovingEntry {
                        id: String::new(),
                        disabled: true,
                        mounted: None,
                    });
                }
                if let Some(slot) = list.get_mut(index) {
                    slot.id.clone_from(&id);
                    slot.disabled = disabled;
                }
            }
        }));
        use_drop(move || {
            if let Some((reg_idx, reg_id)) = last_reg.take()
                && let Ok(mut list) = self.items.try_write()
                && let Some(slot) = list.get_mut(reg_idx)
                && slot.id == reg_id
            {
                slot.id.clear();
                slot.disabled = true;
                slot.mounted = None;
            }
        });
    }

    /// Stores a cross-platform `MountedData` handle for item `index` (Web/Desktop/Blitz focus).
    pub fn register_mounted(mut self, index: usize, mounted: Rc<MountedData>) {
        if let Ok(mut list) = self.items.try_write() {
            if list.len() <= index {
                list.resize_with(index + 1, || RovingEntry {
                    id: String::new(),
                    disabled: true,
                    mounted: None,
                });
            }
            if let Some(slot) = list.get_mut(index) {
                slot.mounted = Some(mounted);
            }
        }
    }

    /// Synchronizes all roving entries in a single hook call (safe when item counts vary dynamically).
    pub fn sync_items(mut self, entries: Vec<(String, bool)>) {
        use_effect(use_reactive!(|(entries,)| {
            let next: Vec<RovingEntry> = entries
                .into_iter()
                .map(|(id, disabled)| RovingEntry { id, disabled, mounted: None })
                .collect();
            if *self.items.peek() != next {
                self.items.set(next);
            }
        }));
    }

    /// Returns `true` when `index` is the active `tabindex="0"` stop (falling back to first enabled).
    pub fn is_tab_stop(self, index: usize) -> bool {
        let focused = *self.focused_index.read();
        let items = self.items.read();
        let active = match items.get(focused) {
            Some(e) if e.disabled => items.iter().position(|it| !it.disabled),
            None if !items.is_empty() => items.iter().position(|it| !it.disabled),
            _ => Some(focused),
        };
        match active {
            Some(idx) => idx == index,
            None => self.tabbable_when_empty && items.get(index).is_some_and(|e| !e.disabled),
        }
    }

    /// Updates `focused_index` to `index` without forcing DOM focus (use in `onfocus`).
    pub fn set_focused(mut self, index: usize) {
        if *self.focused_index.peek() != index {
            self.focused_index.set(index);
        }
    }

    /// Sets `focused_index` to `index` and moves focus cross-platform via `MountedData` or DOM ID.
    pub fn focus_index(mut self, index: usize) {
        self.focused_index.set(index);
        let (mounted, id) = {
            let items = self.items.peek();
            let entry = items.get(index);
            let m = entry.and_then(|e| e.mounted.clone());
            let id = entry
                .filter(|e| !e.id.is_empty())
                .map_or_else(|| self.item_id(index), |e| e.id.clone());
            (m, id)
        };
        dom::focus_mounted(mounted, &id);
    }

    /// Moves focus by `delta`, skipping disabled items, and returns the target index.
    pub fn focus_move(self, current: usize, delta: isize, roving_loop: bool) -> usize {
        let target = {
            let items = self.items.peek();
            next_enabled_entry(current, &items, delta, roving_loop)
        };
        self.focus_index(target);
        target
    }

    /// Moves focus to the first enabled item and returns its index.
    pub fn focus_first(self) -> usize {
        let target = self.items.peek().iter().position(|e| !e.disabled).unwrap_or(0);
        self.focus_index(target);
        target
    }

    /// Moves focus to the last enabled item and returns its index.
    pub fn focus_last(self) -> usize {
        let target = self.items.peek().iter().rposition(|e| !e.disabled).unwrap_or(0);
        self.focus_index(target);
        target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_disabled_items_with_loop() {
        let disabled = [false, true, true, false];
        assert_eq!(roving_next_enabled(0, &disabled, 1, true), 3);
        assert_eq!(roving_next_enabled(3, &disabled, 1, true), 0);
        assert_eq!(roving_next_enabled(0, &disabled, -1, true), 3);
    }

    #[test]
    fn clamps_without_loop() {
        let disabled = [true, false, true, false, true];
        assert_eq!(roving_first_enabled(&disabled), 1);
        assert_eq!(roving_last_enabled(&disabled), 3);
        assert_eq!(roving_next_enabled(3, &disabled, 1, false), 3);
        assert_eq!(roving_next_enabled(1, &disabled, -1, false), 1);
    }

    #[test]
    fn handles_empty_and_all_disabled() {
        assert_eq!(roving_next_enabled(0, &[], 1, true), 0);
        assert_eq!(roving_first_enabled(&[true, true]), 0);
        assert_eq!(roving_last_enabled(&[true, true]), 0);
        assert_eq!(roving_next_enabled(1, &[true, true, true], 1, true), 1);
    }
}
