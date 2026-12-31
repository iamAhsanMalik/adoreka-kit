//! Shared context, activation direction, and pure roving helpers for `Tabs`.

use dioxus::prelude::*;

use crate::core::events::ChangeEventDetails;
use crate::core::{Orientation, RovingState};

/// Reason a tab selection change was requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabsChangeReason {
    #[default]
    None,
    Disabled,
    Missing,
    Initial,
}

impl TabsChangeReason {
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
    Left,
    Right,
    Up,
    Down,
    #[default]
    None,
}

impl TabsActivationDirection {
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

/// Geometry metrics published to [`super::Indicator`] via `--active-tab-*` vars.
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

/// Computes activation direction between previous and next tab indices.
#[must_use]
pub fn compute_activation_direction(
    orientation: Orientation,
    prev: Option<usize>,
    next: Option<usize>,
) -> TabsActivationDirection {
    let (Some(p), Some(n)) = (prev, next) else {
        return TabsActivationDirection::None;
    };
    if p == n {
        return TabsActivationDirection::None;
    }
    match (orientation, n > p) {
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
    let len = tabs.len();
    if len == 0 {
        return None;
    }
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
    if last { tabs.iter().rposition(|t| !t.disabled) } else { tabs.iter().position(|t| !t.disabled) }
}

/// Shared reactive state provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct TabsContext {
    pub active_value: Memo<Option<String>>,
    pub set_active: Callback<Option<String>>,
    pub orientation: ReadSignal<Orientation>,
    pub activation_direction: Signal<TabsActivationDirection>,
    pub activate_on_focus: Signal<bool>,
    pub loop_focus: Signal<bool>,
    pub tabs: Signal<Vec<TabEntry>>,
    pub list_origin: Signal<Option<(f64, f64, f64, f64)>>,
    pub active_tab_metrics: Signal<Option<ActiveTabMetrics>>,
    pub roving: RovingState,
    pub base_id: Signal<String>,
    pub on_value_change: Callback<(String, ChangeEventDetails<TabsChangeReason>)>,
}

impl TabsContext {
    #[must_use]
    pub fn is_active(&self, value: &str) -> bool {
        self.active_value.read().as_deref() == Some(value)
    }

    #[must_use]
    pub fn panel_id(&self, value: &str) -> String {
        format!("{}-panel-{}", self.base_id.read(), sanitize_id(value))
    }

    #[must_use]
    pub fn tab_id(&self, value: &str) -> String {
        if let Some(entry) = self.tabs.read().iter().find(|t| t.value == value) {
            return entry.id.clone();
        }
        format!("{}-tab-{}", self.base_id.read(), sanitize_id(value))
    }

    pub fn register_tab(&mut self, value: String, id: String, disabled: bool) {
        let mut is_new = false;
        {
            let mut list = self.tabs.write();
            if let Some(entry) = list.iter_mut().find(|t| t.value == value) {
                entry.id = id;
                entry.disabled = disabled;
            } else {
                list.push(TabEntry { value: value.clone(), id, disabled });
                is_new = true;
            }
        }
        if is_new && !disabled && self.active_value.peek().is_none() {
            self.request_select(value, TabsChangeReason::Initial);
        }
    }

    pub fn unregister_tab(&mut self, value: &str) {
        let fallback = {
            let Ok(mut list) = self.tabs.try_write() else {
                return;
            };
            list.retain(|t| t.value != value);
            if self.is_active(value) {
                list.iter().find(|t| !t.disabled).map(|t| t.value.clone())
            } else {
                None
            }
        };
        if let Some(next) = fallback {
            self.request_select(next, TabsChangeReason::Missing);
        }
    }

    pub fn request_select(&mut self, next_value: String, reason: TabsChangeReason) {
        if self.is_active(&next_value) {
            return;
        }
        let details = ChangeEventDetails::new(reason);
        self.on_value_change.call((next_value.clone(), details.clone()));
        if details.is_canceled() {
            return;
        }
        let (prev_idx, next_idx) = {
            let list = self.tabs.read();
            let active = self.active_value.read();
            let prev = active.as_deref().and_then(|v| list.iter().position(|t| t.value == v));
            let next = list.iter().position(|t| t.value == next_value);
            (prev, next)
        };
        self.activation_direction.set(compute_activation_direction(
            (self.orientation)(),
            prev_idx,
            next_idx,
        ));
        self.set_active.call(Some(next_value));
    }
}

fn sanitize_id(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect()
}
