//! Roving-tabindex keyboard navigation math and DOM focus state shared across composite widgets.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::dom;
use crate::core::hooks::use_unique_id;

static NEXT_ROVING_TOKEN: AtomicU64 = AtomicU64::new(1);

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

#[derive(Clone, PartialEq, Eq)]
struct RovingEntry {
    id: String,
    disabled: bool,
    token: u64,
}

fn clear_roving_slot(
    mut items: Signal<Vec<RovingEntry>>,
    mut mounted: CopyValue<HashMap<usize, Rc<MountedData>>>,
    old_idx: usize,
    token: u64,
) {
    let matches =
        items.try_peek().is_ok_and(|list| list.get(old_idx).is_some_and(|cur| cur.token == token));
    if matches {
        if let Ok(mut list) = items.try_write()
            && let Some(slot) = list.get_mut(old_idx)
        {
            slot.id.clear();
            slot.disabled = true;
            slot.token = 0;
        }
        if let Ok(mut map) = mounted.try_write() {
            map.remove(&old_idx);
        }
    }
}

/// Reactive roving-tabindex registry tracking item DOM IDs, disabled state, and active focus.
#[derive(Clone, Copy)]
pub struct RovingState {
    base_id: Signal<String>,
    /// Currently active roving tab-stop index.
    pub focused_index: Signal<usize>,
    has_active: Signal<bool>,
    items: Signal<Vec<RovingEntry>>,
    mounted: CopyValue<HashMap<usize, Rc<MountedData>>>,
    tabbable_when_empty: bool,
}

/// Creates a [`RovingState`] rooted at `initial_index`.
pub fn use_roving_state(initial_index: usize) -> RovingState {
    let base_id = use_unique_id();
    let focused_index = use_signal(|| initial_index);
    let has_active = use_signal(|| false);
    let items = use_signal(Vec::new);
    let mounted = use_hook(|| CopyValue::new(HashMap::new()));
    RovingState { base_id, focused_index, has_active, items, mounted, tabbable_when_empty: false }
}

impl RovingState {
    /// Returns a deterministic DOM element ID for item `index`.
    pub fn item_id(self, index: usize) -> String {
        let base = self.base_id.peek();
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
        let token = use_hook(|| NEXT_ROVING_TOKEN.fetch_add(1, Ordering::Relaxed));
        let mut last_idx = use_hook(|| CopyValue::new(None::<usize>));
        use_effect(use_reactive!(|(index, id, disabled)| {
            if let Some(old_idx) = last_idx.peek().filter(|&oi| oi != index) {
                clear_roving_slot(self.items, self.mounted, old_idx, token);
            }
            if *last_idx.peek() != Some(index) {
                last_idx.set(Some(index));
            }
            let needs_update = self
                .items
                .peek()
                .get(index)
                .is_none_or(|c| c.id != id || c.disabled != disabled || c.token != token);
            if needs_update {
                let mut list = self.items.write();
                if list.len() <= index {
                    list.resize_with(index + 1, || RovingEntry {
                        id: String::new(),
                        disabled: true,
                        token: 0,
                    });
                }
                if let Some(slot) = list.get_mut(index) {
                    slot.id.clone_from(&id);
                    slot.disabled = disabled;
                    slot.token = token;
                }
            }
        }));
        use_drop(move || {
            if let Some(reg_idx) = last_idx.try_write().ok().and_then(|mut g| g.take()) {
                clear_roving_slot(self.items, self.mounted, reg_idx, token);
            }
        });
    }

    /// Stores a cross-platform `MountedData` handle for item `index` (Web/Desktop/Blitz focus).
    pub fn register_mounted(mut self, index: usize, mounted: Rc<MountedData>) {
        if let Ok(mut map) = self.mounted.try_write() {
            map.insert(index, mounted);
        }
    }

    /// Synchronizes all roving entries in a single hook call (safe when item counts vary dynamically).
    pub fn sync_items(mut self, entries: Vec<(String, bool)>) {
        use_effect(use_reactive!(|(entries,)| {
            let next: Vec<RovingEntry> = entries
                .into_iter()
                .map(|(id, disabled)| RovingEntry { id, disabled, token: 0 })
                .collect();
            let changed = {
                let prev = self.items.peek();
                let same = prev.len() == next.len()
                    && prev
                        .iter()
                        .zip(&next)
                        .all(|(a, b)| a.id == b.id && a.disabled == b.disabled);
                if !same && let Ok(mut map) = self.mounted.try_write() {
                    map.retain(|&idx, _| {
                        idx < next.len()
                            && prev
                                .get(idx)
                                .is_none_or(|p| next.get(idx).is_some_and(|n| p.id == n.id))
                    });
                }
                !same
            };
            if changed {
                self.items.set(next);
            }
        }));
    }

    /// Returns `true` when `index` is the active `tabindex="0"` stop (falling back to first enabled).
    pub fn is_tab_stop(self, index: usize) -> bool {
        let items = self.items.read();
        if items.is_empty() {
            return (self.tabbable_when_empty && !*self.has_active.read())
                || *self.focused_index.read() == index;
        }
        let focused = *self.focused_index.read();
        let active = match items.get(focused) {
            Some(e) if !e.disabled => Some(focused),
            _ => items.iter().position(|it| !it.disabled),
        };
        active == Some(index)
    }

    /// Resets active focus state so `with_tabbable_when_empty` groups return to tabbable mode.
    pub fn clear_focus(mut self) {
        if *self.has_active.peek() {
            self.has_active.set(false);
        }
    }

    /// Updates `focused_index` to `index` without forcing DOM focus (use in `onfocus`).
    pub fn set_focused(mut self, index: usize) {
        if !*self.has_active.peek() {
            self.has_active.set(true);
        }
        if *self.focused_index.peek() != index {
            self.focused_index.set(index);
        }
    }

    /// Sets `focused_index` to `index` and moves focus cross-platform via `MountedData` or DOM ID.
    pub fn focus_index(self, index: usize) {
        self.set_focused(index);
        let mounted = self.mounted.try_peek().ok().and_then(|m| m.get(&index).cloned());
        let id = self
            .items
            .peek()
            .get(index)
            .filter(|e| !e.id.is_empty())
            .map_or_else(|| self.item_id(index), |e| e.id.clone());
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

    /// Returns `true` when at least one registered, enabled item is present (reactive).
    pub fn has_enabled_item(self) -> bool {
        self.items.read().iter().any(|e| !e.id.is_empty() && !e.disabled)
    }

    /// Moves focus to the first enabled item and returns its index.
    pub fn focus_first(self) -> usize {
        let Some(target) = self.items.peek().iter().position(|e| !e.disabled) else {
            return *self.focused_index.peek();
        };
        self.focus_index(target);
        target
    }

    /// Moves focus to the last enabled item and returns its index.
    pub fn focus_last(self) -> usize {
        let Some(target) = self.items.peek().iter().rposition(|e| !e.disabled) else {
            return *self.focused_index.peek();
        };
        self.focus_index(target);
        target
    }
}
