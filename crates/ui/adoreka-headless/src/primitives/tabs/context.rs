//! Shared reactive context, state types, and pure navigation helpers for `primitives::tabs`.

use dioxus::prelude::*;

use crate::core::Orientation;
use crate::core::events::ChangeEventDetails;
use crate::core::roving::RovingState;

/// Data attribute names emitted by the tabs primitive.
pub mod data_attrs {
    /// Present on the currently active tab.
    pub const ACTIVE: &str = "data-active";
    /// Present on the currently selected tab.
    pub const SELECTED: &str = "data-selected";
    /// Present when the tabs root or an individual tab is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present on inactive panels when kept mounted.
    pub const HIDDEN: &str = "data-hidden";
    /// Reflects `"horizontal"` or `"vertical"` orientation.
    pub const ORIENTATION: &str = "data-orientation";
    /// Reflects the directional transition of the latest tab activation.
    pub const ACTIVATION_DIRECTION: &str = "data-activation-direction";
}

/// CSS custom property names emitted on [`super::Indicator`].
pub mod css_vars {
    /// Distance from the left edge of the tab list to the active tab.
    pub const ACTIVE_TAB_LEFT: &str = "--active-tab-left";
    /// Distance from the right edge of the tab list to the active tab.
    pub const ACTIVE_TAB_RIGHT: &str = "--active-tab-right";
    /// Distance from the top edge of the tab list to the active tab.
    pub const ACTIVE_TAB_TOP: &str = "--active-tab-top";
    /// Distance from the bottom edge of the tab list to the active tab.
    pub const ACTIVE_TAB_BOTTOM: &str = "--active-tab-bottom";
    /// Width of the active tab.
    pub const ACTIVE_TAB_WIDTH: &str = "--active-tab-width";
    /// Height of the active tab.
    pub const ACTIVE_TAB_HEIGHT: &str = "--active-tab-height";
}

/// Direction from the previously active tab to the newly active tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivationDirection {
    /// Activated a tab to the left of the previous tab.
    Left,
    /// Activated a tab to the right of the previous tab.
    Right,
    /// Activated a tab above the previous tab.
    Up,
    /// Activated a tab below the previous tab.
    Down,
    /// Initial render or unchanged tab.
    #[default]
    None,
}

impl ActivationDirection {
    /// Returns the `data-activation-direction` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Up => "up",
            Self::Down => "down",
            Self::None => "none",
        }
    }
}

/// Reason why the active tab value changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabsChangeReason {
    /// User clicked or activated a tab button.
    TabPress,
    /// Keyboard arrow/home/end navigation activated the tab.
    KeyboardNavigation,
    /// Value changed programmatically.
    Programmatic,
}

/// Snapshot of the current tabs state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsState {
    /// Currently selected tab value.
    pub value: String,
    /// Active orientation (`Horizontal` or `Vertical`).
    pub orientation: Orientation,
    /// Direction of the most recent tab switch.
    pub activation_direction: ActivationDirection,
    /// Whether the entire tab group is disabled.
    pub disabled: bool,
}

/// Metadata registered for each mounted tab item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabEntry {
    /// Unique tab value.
    pub value: String,
    /// Positional index within the tab list.
    pub index: usize,
    /// Whether this tab is disabled.
    pub disabled: bool,
}

/// Computes the directional transition between two tab indices.
#[must_use]
pub const fn compute_activation_direction(
    orientation: Orientation,
    previous_index: Option<usize>,
    next_index: Option<usize>,
) -> ActivationDirection {
    let (Some(prev), Some(next)) = (previous_index, next_index) else {
        return ActivationDirection::None;
    };
    if next == prev {
        return ActivationDirection::None;
    }
    match (orientation, next > prev) {
        (Orientation::Horizontal, true) => ActivationDirection::Right,
        (Orientation::Horizontal, false) => ActivationDirection::Left,
        (Orientation::Vertical, true) => ActivationDirection::Down,
        (Orientation::Vertical, false) => ActivationDirection::Up,
    }
}

/// Resolves the next enabled tab index moving by `delta` (`-1` or `1`).
#[must_use]
pub fn resolve_adjacent_enabled_index(
    tabs: &[TabEntry],
    current_index: usize,
    delta: isize,
    loop_focus: bool,
) -> Option<usize> {
    let len = tabs.len();
    if len == 0 || current_index >= len {
        return None;
    }
    let step = if delta >= 0 { 1isize } else { -1isize };
    let mut cursor = current_index;
    for _ in 0..len {
        let next = cursor.checked_add_signed(step);
        cursor = match next {
            Some(i) if i < len => i,
            _ if loop_focus && step > 0 => 0,
            _ if loop_focus => len - 1,
            _ => return None,
        };
        if tabs.get(cursor).is_some_and(|tab| !tab.disabled) {
            return Some(cursor);
        }
    }
    None
}

/// Finds the first or last enabled tab index.
#[must_use]
pub fn resolve_edge_enabled_index(tabs: &[TabEntry], last: bool) -> Option<usize> {
    if last {
        tabs.iter().rposition(|t| !t.disabled)
    } else {
        tabs.iter().position(|t| !t.disabled)
    }
}

/// Shared reactive state provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct TabsContext {
    pub(crate) base_id: Signal<String>,
    pub(crate) value: Signal<String>,
    pub(crate) set_value: Callback<String>,
    pub(crate) orientation: ReadSignal<Option<Orientation>>,
    pub(crate) horizontal: ReadSignal<bool>,
    pub(crate) roving_loop: ReadSignal<bool>,
    pub(crate) disabled: ReadSignal<bool>,
    pub(crate) activate_on_focus: Signal<bool>,
    pub(crate) activation_direction: Signal<ActivationDirection>,
    pub(crate) tabs: Signal<Vec<TabEntry>>,
    pub(crate) roving: RovingState,
    pub(crate) on_value_change_details:
        Option<Callback<(String, ChangeEventDetails<TabsChangeReason>)>>,
}

impl TabsContext {
    /// Resolves the active orientation, preferring explicit `orientation` over `horizontal`.
    #[must_use]
    pub fn resolved_orientation(&self) -> Orientation {
        (self.orientation)().unwrap_or_else(|| {
            if (self.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical }
        })
    }

    /// Returns the deterministic DOM `id` for a tab value.
    #[must_use]
    pub fn tab_id(&self, value: &str) -> String {
        format!("{}-tab-{value}", (self.base_id)())
    }

    /// Returns the deterministic DOM `id` for a panel value.
    #[must_use]
    pub fn panel_id(&self, value: &str) -> String {
        format!("{}-panel-{value}", (self.base_id)())
    }

    /// Registers or updates a tab entry in the list.
    pub fn register_tab(&mut self, value: String, index: usize, disabled: bool) {
        let mut list = self.tabs.write();
        if let Some(existing) = list.iter_mut().find(|entry| entry.value == value) {
            existing.index = index;
            existing.disabled = disabled;
        } else {
            list.push(TabEntry { value, index, disabled });
            list.sort_by_key(|entry| entry.index);
        }
    }

    /// Selects a tab value if it is enabled and notifies callbacks.
    pub fn select_tab(&mut self, next_value: String, reason: TabsChangeReason) {
        if (self.disabled)() {
            return;
        }
        let current = (self.value)();
        if current == next_value {
            return;
        }
        let tabs = self.tabs.read();
        let prev_idx = tabs.iter().position(|t| t.value == current);
        let next_idx = tabs.iter().position(|t| t.value == next_value);
        let dir = compute_activation_direction(self.resolved_orientation(), prev_idx, next_idx);
        drop(tabs);

        self.activation_direction.set(dir);
        if let Some(cb) = self.on_value_change_details {
            cb.call((next_value.clone(), ChangeEventDetails::new(reason)));
        }
        self.set_value.call(next_value);
    }
}
