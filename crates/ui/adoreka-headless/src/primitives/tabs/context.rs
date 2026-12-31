//! Shared context, state types, and pure-Rust helpers for `Tabs`.

use dioxus::prelude::*;

use crate::core::events::ChangeEventDetails;
use crate::core::roving::{Orientation, RovingState};

/// Reason a tab selection change was requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsChangeReason {
    /// Standard user or programmatic selection change.
    #[default]
    None,
    /// Selection moved automatically because the active tab became disabled.
    Disabled,
    /// Selection moved because the active tab was unmounted.
    Missing,
    /// Implicit initial selection when no `value` or `default_value` was provided.
    Initial,
}

impl TabsChangeReason {
    /// Returns the kebab-case string representation for this reason.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Disabled => "disabled",
            Self::Missing => "missing",
            Self::Initial => "initial",
        }
    }
}

/// Direction of activation relative to the previously active tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsActivationDirection {
    /// Newly active tab is to the left of the previous tab.
    Left,
    /// Newly active tab is to the right of the previous tab.
    Right,
    /// Newly active tab is above the previous tab.
    Up,
    /// Newly active tab is below the previous tab.
    Down,
    /// No prior activation or identical position.
    #[default]
    None,
}

impl TabsActivationDirection {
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

/// Geometry metrics published to [`super::Indicator`] via CSS custom properties.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveTabMetrics {
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
}

/// Metadata registered by each mounted [`super::Tab`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabEntry {
    pub value: String,
    pub id: String,
    pub disabled: bool,
}

/// Computes the activation direction when moving between tab indices.
#[must_use]
pub fn compute_activation_direction(
    orientation: Orientation,
    previous_index: Option<usize>,
    next_index: Option<usize>,
) -> TabsActivationDirection {
    let (Some(prev), Some(next)) = (previous_index, next_index) else {
        return TabsActivationDirection::None;
    };
    if prev == next {
        return TabsActivationDirection::None;
    }
    match (orientation, next > prev) {
        (Orientation::Horizontal, true) => TabsActivationDirection::Right,
        (Orientation::Horizontal, false) => TabsActivationDirection::Left,
        (Orientation::Vertical, true) => TabsActivationDirection::Down,
        (Orientation::Vertical, false) => TabsActivationDirection::Up,
    }
}

/// Finds the next enabled tab index for roving keyboard navigation.
#[must_use]
pub fn resolve_next_enabled_index(
    tabs: &[TabEntry],
    current: usize,
    forward: bool,
    loop_focus: bool,
) -> Option<usize> {
    if tabs.is_empty() {
        return None;
    }
    let len = tabs.len();
    for step in 1..=len {
        let candidate = if forward {
            if current + step < len {
                current + step
            } else if loop_focus {
                (current + step) % len
            } else {
                return None;
            }
        } else if current >= step {
            current - step
        } else if loop_focus {
            len - ((step - current - 1) % len) - 1
        } else {
            return None;
        };
        if tabs.get(candidate).is_some_and(|t| !t.disabled) {
            return Some(candidate);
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

/// Shared reactive state provided by [`super::Root`] to descendants.
#[derive(Clone, Copy)]
pub struct TabsContext {
    pub active_value: Memo<Option<String>>,
    pub set_active_value: Callback<Option<String>>,
    pub orientation: ReadSignal<Orientation>,
    pub activation_direction: Signal<TabsActivationDirection>,
    pub activate_on_focus: Signal<bool>,
    pub loop_focus: Signal<bool>,
    pub tabs: Signal<Vec<TabEntry>>,
    pub list_origin: Signal<Option<(f64, f64, f64, f64)>>,
    pub active_tab_metrics: Signal<Option<ActiveTabMetrics>>,
    pub roving: RovingState,
    pub base_id: Signal<String>,
    pub on_value_change: Option<Callback<(String, ChangeEventDetails<TabsChangeReason>)>>,
}

impl TabsContext {
    /// Returns `true` if `value` is currently the active tab value.
    #[must_use]
    pub fn is_active(&self, value: &str) -> bool {
        (self.active_value)().as_deref().is_some_and(|active| active == value)
    }

    /// Generates a deterministic panel DOM id linked to `value`.
    #[must_use]
    pub fn panel_id(&self, value: &str) -> String {
        format!("{}-panel-{}", (self.base_id)(), sanitize_id_part(value))
    }

    /// Generates a deterministic tab DOM id linked to `value`.
    #[must_use]
    pub fn tab_id(&self, value: &str) -> String {
        if let Some(entry) = self.tabs.read().iter().find(|t| t.value == value) {
            return entry.id.clone();
        }
        format!("{}-tab-{}", (self.base_id)(), sanitize_id_part(value))
    }

    /// Registers or updates a mounted tab entry.
    pub fn register_tab(&mut self, value: String, id: String, disabled: bool) {
        let mut is_new = false;
        let mut list = self.tabs.write();
        if let Some(existing) = list.iter_mut().find(|t| t.value == value) {
            existing.id = id;
            existing.disabled = disabled;
        } else {
            list.push(TabEntry { value: value.clone(), id, disabled });
            is_new = true;
        }
        drop(list);

        if is_new && !disabled && (self.active_value)().is_none() {
            self.request_select(value, TabsChangeReason::Initial);
        }
    }

    /// Unregisters a tab entry on unmount.
    pub fn unregister_tab(&mut self, value: &str) {
        let mut list = self.tabs.write();
        list.retain(|t| t.value != value);
        let fallback = if self.is_active(value) {
            list.iter().find(|t| !t.disabled).map(|t| t.value.clone())
        } else {
            None
        };
        drop(list);

        if let Some(next_value) = fallback {
            self.request_select(next_value, TabsChangeReason::Missing);
        }
    }

    /// Requests activating `next_value`, honoring `details.cancel()`.
    pub fn request_select(&mut self, next_value: String, reason: TabsChangeReason) {
        if self.is_active(&next_value) {
            return;
        }
        let details = ChangeEventDetails::new(reason);
        if let Some(handler) = self.on_value_change {
            handler.call((next_value.clone(), details.clone()));
        }
        if details.is_canceled() {
            return;
        }

        let (prev_idx, next_idx) = {
            let list = self.tabs.read();
            let active = (self.active_value)();
            let prev = active.as_deref().and_then(|val| list.iter().position(|t| t.value == val));
            let next = list.iter().position(|t| t.value == next_value);
            (prev, next)
        };

        let direction = compute_activation_direction((self.orientation)(), prev_idx, next_idx);
        self.activation_direction.set(direction);
        self.set_active_value.call(Some(next_value));
    }
}

/// Replaces characters unsafe for HTML IDs with `-`.
#[must_use]
fn sanitize_id_part(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect()
}

/// Retrieves [`TabsContext`] from Dioxus context.
#[must_use]
pub fn use_tabs_context() -> TabsContext {
    use_context::<TabsContext>()
}
