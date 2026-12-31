//! Shared reactive context, state types, and pure helpers for `Collapsible`.

use dioxus::prelude::*;

use super::css_vars;
use crate::core::AnimatedOpen;
use crate::core::render::TransitionStatus;

/// Reason passed inside [`crate::core::events::ChangeEventDetails`] when `open` changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CollapsibleChangeReason {
    /// User activated the [`super::Trigger`] button.
    TriggerPress,
    /// Programmatic or unspecified open-state change.
    None,
}

impl CollapsibleChangeReason {
    /// Returns the kebab-case reason string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TriggerPress => "trigger-press",
            Self::None => "none",
        }
    }
}

/// Snapshot state for `Collapsible` parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollapsibleState {
    /// Whether the collapsible panel is currently open.
    pub open: bool,
    /// Whether the component ignores user interaction.
    pub disabled: bool,
    /// Current enter/exit transition phase.
    pub transition_status: TransitionStatus,
}

/// Resolved `hidden` attribute mode for [`super::Panel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelHiddenMode {
    /// Panel is open or animating; omit `hidden`.
    Visible,
    /// Panel is closed with `hidden_until_found = true`; render `hidden="until-found"`.
    UntilFound,
    /// Panel is closed with `keep_mounted = true`; render boolean `hidden`.
    Hidden,
    /// Panel is closed and unmounted from the DOM.
    Unmounted,
}

impl PanelHiddenMode {
    /// Resolves how [`super::Panel`] should render when closed or animating.
    #[must_use]
    pub const fn resolve(
        open: bool,
        present: bool,
        keep_mounted: bool,
        hidden_until_found: bool,
    ) -> Self {
        if open || present {
            return Self::Visible;
        }
        if hidden_until_found {
            return Self::UntilFound;
        }
        if keep_mounted {
            return Self::Hidden;
        }
        Self::Unmounted
    }

    /// Returns the `hidden` attribute value when mounted and hidden.
    #[must_use]
    pub const fn hidden_attr(self) -> Option<&'static str> {
        match self {
            Self::UntilFound => Some("until-found"),
            Self::Hidden => Some(""),
            Self::Visible | Self::Unmounted => None,
        }
    }

    /// Returns whether the panel element should remain mounted in the DOM.
    #[must_use]
    pub const fn is_mounted(self) -> bool {
        !matches!(self, Self::Unmounted)
    }
}

/// Formats Blitz-safe inline CSS custom properties for panel size hooks.
#[must_use]
pub fn format_panel_size_vars(width_px: Option<f64>, height_px: Option<f64>) -> Option<String> {
    match (height_px, width_px) {
        (Some(h), Some(w)) => {
            Some(format!("{}: {h}px; {}: {w}px;", css_vars::PANEL_HEIGHT, css_vars::PANEL_WIDTH))
        }
        (Some(h), None) => Some(format!("{}: {h}px;", css_vars::PANEL_HEIGHT)),
        (None, Some(w)) => Some(format!("{}: {w}px;", css_vars::PANEL_WIDTH)),
        (None, None) => None,
    }
}

/// Shared reactive state provided by [`super::Root`] to descendants.
#[derive(Clone, Copy)]
pub struct CollapsibleContext {
    /// Current open state (controlled or uncontrolled).
    pub open: Memo<bool>,
    /// Whether the entire collapsible is disabled.
    pub disabled: ReadSignal<bool>,
    /// Animated exit-presence controller for [`super::Panel`].
    pub animated: AnimatedOpen,
    /// Resolved panel DOM `id` used for `aria-controls`.
    pub panel_id: Signal<String>,
    /// Whether the panel element is currently mounted.
    pub panel_mounted: Signal<bool>,
    /// Internal callback invoked to request an open-state change with a reason.
    pub request_open_change: Callback<(bool, CollapsibleChangeReason)>,
}

impl CollapsibleContext {
    /// Requests toggling between open and closed due to a trigger press.
    pub fn toggle(self, trigger_disabled: bool) {
        if (self.disabled)() || trigger_disabled {
            return;
        }
        let next = !(self.open)();
        self.request_open_change.call((next, CollapsibleChangeReason::TriggerPress));
    }
}
