//! Shared reactive context, state types, and pure helpers for `Collapsible`.

use dioxus::prelude::*;

use crate::core::render::TransitionStatus;

use super::css_vars;

/// Reason passed inside `ChangeEventDetails` when `open` changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CollapsibleChangeReason {
    /// User activated [`super::Trigger`].
    TriggerPress,
    /// Programmatic or unspecified change.
    #[default]
    None,
}

impl CollapsibleChangeReason {
    /// Returns the Base UI kebab-case reason string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TriggerPress => "trigger-press",
            Self::None => "none",
        }
    }
}

/// Snapshot state shared by `Root`, `Trigger`, and `Panel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollapsibleState {
    pub open: bool,
    pub disabled: bool,
    pub transition_status: TransitionStatus,
}

/// Resolved DOM mount & `hidden` attribute mode for [`super::Panel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelHiddenMode {
    Visible,
    UntilFound,
    Hidden,
    Unmounted,
}

impl PanelHiddenMode {
    /// Resolves how [`super::Panel`] renders (`hidden_until_found` overrides `keep_mounted`).
    #[must_use]
    pub const fn resolve(
        open: bool,
        animating: bool,
        keep_mounted: bool,
        hidden_until_found: bool,
    ) -> Self {
        if open || animating {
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

    /// Returns the HTML `hidden` attribute value when mounted and hidden.
    #[must_use]
    pub const fn hidden_attr(self) -> Option<&'static str> {
        match self {
            Self::UntilFound => Some("until-found"),
            Self::Hidden => Some(""),
            Self::Visible | Self::Unmounted => None,
        }
    }

    /// Returns `true` when the panel element should stay mounted in the DOM.
    #[must_use]
    pub const fn is_mounted(self) -> bool {
        !matches!(self, Self::Unmounted)
    }
}

/// Formats Blitz-safe inline CSS variable declarations for [`super::Panel`].
#[must_use]
pub fn format_panel_size_vars(
    is_open: bool,
    width_px: Option<f64>,
    height_px: Option<f64>,
) -> String {
    let fallback = if is_open { "auto" } else { "0px" };
    let h = height_px.map_or_else(|| fallback.to_owned(), |v| format!("{v}px"));
    let w = width_px.map_or_else(|| fallback.to_owned(), |v| format!("{v}px"));
    format!("{}: {h}; {}: {w};", css_vars::PANEL_HEIGHT, css_vars::PANEL_WIDTH)
}

/// Shared context provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct CollapsibleContext {
    pub open: Memo<bool>,
    pub disabled: ReadSignal<bool>,
    pub panel_id: Signal<String>,
    pub panel_mounted: Signal<bool>,
    pub request_open_change: Callback<(bool, CollapsibleChangeReason)>,
}

impl CollapsibleContext {
    /// Requests toggling between open and closed due to a trigger press.
    pub fn toggle(self, trigger_disabled: bool) {
        if (self.disabled)() || trigger_disabled {
            return;
        }
        self.request_open_change.call((!(self.open)(), CollapsibleChangeReason::TriggerPress));
    }
}
