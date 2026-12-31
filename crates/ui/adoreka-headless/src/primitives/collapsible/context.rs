//! Shared reactive context, state types, and pure helpers for `primitives::collapsible`.

use dioxus::prelude::*;

use crate::core::events::ChangeEventDetails;
use crate::core::render::TransitionStatus;

/// Data attribute names emitted by the collapsible primitive.
pub mod data_attrs {
    /// Present when the collapsible panel is expanded.
    pub const OPEN: &str = "data-open";
    /// Present when the collapsible panel is collapsed.
    pub const CLOSED: &str = "data-closed";
    /// Present on the trigger when its associated panel is expanded.
    pub const PANEL_OPEN: &str = "data-panel-open";
    /// Present when the collapsible root or trigger is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present during the opening transition frame.
    pub const STARTING_STYLE: &str = "data-starting-style";
    /// Present during the closing transition frame.
    pub const ENDING_STYLE: &str = "data-ending-style";
}

/// CSS custom property names emitted on the collapsible panel.
pub mod css_vars {
    /// Inline style variable exposing the measured or resolved panel height.
    pub const PANEL_HEIGHT: &str = "--collapsible-panel-height";
    /// Inline style variable exposing the measured or resolved panel width.
    pub const PANEL_WIDTH: &str = "--collapsible-panel-width";
}

/// Reason why the collapsible open state changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollapsibleChangeReason {
    /// Trigger button was activated.
    TriggerPress,
    /// Browser `beforematch` revealed a `hidden="until-found"` panel.
    UntilFound,
    /// State changed programmatically.
    Programmatic,
}

/// Snapshot of the current collapsible state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollapsibleState {
    /// Whether the panel is currently open.
    pub open: bool,
    /// Whether interaction is disabled.
    pub disabled: bool,
    /// Active CSS transition phase for the panel.
    pub transition_status: TransitionStatus,
}

impl CollapsibleState {
    /// Returns `"open"` or `"closed"` for `data-state`.
    #[must_use]
    pub const fn data_state(self) -> &'static str {
        if self.open { "open" } else { "closed" }
    }
}

/// Formats `--collapsible-panel-height` and `--collapsible-panel-width` inline CSS variables.
#[must_use]
pub fn panel_css_vars(
    is_open: bool,
    measured_height_px: Option<f64>,
    measured_width_px: Option<f64>,
) -> String {
    let height = if is_open {
        measured_height_px.map_or_else(|| "auto".to_owned(), |px| format!("{px}px"))
    } else {
        "0px".to_owned()
    };
    let width = if is_open {
        measured_width_px.map_or_else(|| "auto".to_owned(), |px| format!("{px}px"))
    } else {
        "0px".to_owned()
    };
    format!("{}: {height}; {}: {width};", css_vars::PANEL_HEIGHT, css_vars::PANEL_WIDTH)
}

/// Shared context provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct CollapsibleContext {
    pub(crate) open: Signal<bool>,
    pub(crate) set_open: Callback<bool>,
    pub(crate) disabled: ReadSignal<bool>,
    pub(crate) keep_mounted: ReadSignal<bool>,
    pub(crate) panel_id: Signal<String>,
    pub(crate) on_open_change_details:
        Option<Callback<(bool, ChangeEventDetails<CollapsibleChangeReason>)>>,
}

impl CollapsibleContext {
    /// Returns the current [`CollapsibleState`] snapshot.
    #[must_use]
    pub fn state(&self) -> CollapsibleState {
        CollapsibleState {
            open: (self.open)(),
            disabled: (self.disabled)(),
            transition_status: TransitionStatus::Idle,
        }
    }

    /// Toggles the open state unless disabled.
    pub fn toggle(&self, reason: CollapsibleChangeReason) {
        if (self.disabled)() {
            return;
        }
        let next = !(self.open)();
        if let Some(cb) = self.on_open_change_details {
            cb.call((next, ChangeEventDetails::new(reason)));
        }
        self.set_open.call(next);
    }
}
