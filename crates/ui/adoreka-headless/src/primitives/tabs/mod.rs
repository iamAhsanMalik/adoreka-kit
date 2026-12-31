//! Headless `Tabs` primitive with MUI Base UI API parity.
//!
//! Exports [`Root`], [`List`], [`Tab`], [`Indicator`], and [`Panel`], plus
//! backward-compatibility aliases [`Trigger`] (`Tab`) and [`Content`] (`Panel`).

pub mod context;
pub mod indicator;
pub mod list;
pub mod panel;
pub mod root;
pub mod tab;

#[cfg(test)]
mod tests;

pub use context::{
    ActiveTabMetrics, TabEntry, TabsActivationDirection, TabsChangeReason, TabsContext,
};
pub use indicator::{Indicator, IndicatorProps};
pub use list::{List, ListProps};
pub use panel::{Panel, PanelProps};
pub use root::{Root, RootProps};
pub use tab::{Tab, TabProps};

/// Backward-compatibility aliases.
pub use panel::Panel as Content;
pub use tab::Tab as Trigger;

/// Canonical `data-*` attribute names matching MUI Base UI `Tabs`.
pub mod data_attrs {
    pub const ACTIVE: &str = "data-active";
    pub const DISABLED: &str = "data-disabled";
    pub const HIDDEN: &str = "data-hidden";
    pub const ORIENTATION: &str = "data-orientation";
    pub const ACTIVATION_DIRECTION: &str = "data-activation-direction";
}

/// Canonical CSS custom property names published on [`Indicator`].
pub mod css_vars {
    pub const ACTIVE_TAB_LEFT: &str = "--active-tab-left";
    pub const ACTIVE_TAB_RIGHT: &str = "--active-tab-right";
    pub const ACTIVE_TAB_TOP: &str = "--active-tab-top";
    pub const ACTIVE_TAB_BOTTOM: &str = "--active-tab-bottom";
    pub const ACTIVE_TAB_WIDTH: &str = "--active-tab-width";
    pub const ACTIVE_TAB_HEIGHT: &str = "--active-tab-height";
}
