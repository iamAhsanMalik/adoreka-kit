//! Accessible compound `Collapsible` primitive.
//!
//! Vertical slice providing [`Root`], [`Trigger`], and [`Panel`] (plus
//! backward-compatibility aliases [`Content`] and [`ContentProps`]).

pub mod context;
pub mod panel;
pub mod root;
pub mod trigger;

#[cfg(test)]
mod tests;

pub use context::{
    CollapsibleChangeReason, CollapsibleContext, CollapsibleState, PanelHiddenMode,
};
pub use panel::{Panel, PanelProps};
pub use root::{Root, RootProps};
pub use trigger::{Trigger, TriggerProps};

/// Backward-compatibility alias for [`Panel`].
pub use Panel as Content;
/// Backward-compatibility alias for [`PanelProps`].
pub use PanelProps as ContentProps;

/// Canonical `data-*` attribute names for `Collapsible`.
pub mod data_attrs {
    /// Present on [`super::Root`] and [`super::Panel`] when open.
    pub const OPEN: &str = "data-open";
    /// Present on [`super::Root`] and [`super::Panel`] when closed.
    pub const CLOSED: &str = "data-closed";
    /// Present on [`super::Trigger`] when the panel is open.
    pub const PANEL_OPEN: &str = "data-panel-open";
    /// Present on [`super::Root`], [`super::Trigger`], or [`super::Panel`] when disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present when the panel begins animating in.
    pub const STARTING_STYLE: &str = "data-starting-style";
    /// Present when the panel is animating out.
    pub const ENDING_STYLE: &str = "data-ending-style";
}

/// Canonical CSS custom property names exposed on [`super::Panel`].
pub mod css_vars {
    /// Measured panel height hook (e.g. `120px`), exposed without `document::eval`.
    pub const PANEL_HEIGHT: &str = "--collapsible-panel-height";
    /// Measured panel width hook (e.g. `320px`), exposed without `document::eval`.
    pub const PANEL_WIDTH: &str = "--collapsible-panel-width";
}
