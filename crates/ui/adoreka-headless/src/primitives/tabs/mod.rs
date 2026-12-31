//! Accessible compound `Tabs` primitive.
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
    use_tabs_context,
};
pub use indicator::{Indicator, IndicatorProps};
pub use list::{List, ListProps};
pub use panel::{Panel, PanelProps};
pub use root::{Root, RootProps};
pub use tab::{Tab, TabProps};

/// Backward-compatibility alias for [`Panel`].
pub use panel::Panel as Content;
/// Backward-compatibility alias for [`Tab`].
pub use tab::Tab as Trigger;

/// Canonical `data-*` attribute names for `Tabs`.
pub mod data_attrs {
    /// Present on the active [`super::Tab`].
    pub const ACTIVE: &str = "data-active";
    /// Present on a disabled [`super::Tab`].
    pub const DISABLED: &str = "data-disabled";
    /// Present on a hidden [`super::Panel`] or unmeasured [`super::Indicator`].
    pub const HIDDEN: &str = "data-hidden";
    /// Tabs orientation (`"horizontal"` or `"vertical"`).
    pub const ORIENTATION: &str = "data-orientation";
    /// Direction of the most recent tab activation (`"left"`, `"right"`, `"up"`, `"down"`, `"none"`).
    pub const ACTIVATION_DIRECTION: &str = "data-activation-direction";
}

/// Canonical CSS custom property names exposed on [`super::Indicator`].
pub mod css_vars {
    /// Active tab left offset relative to the list padding box.
    pub const ACTIVE_TAB_LEFT: &str = "--active-tab-left";
    /// Active tab right offset relative to the list padding box.
    pub const ACTIVE_TAB_RIGHT: &str = "--active-tab-right";
    /// Active tab top offset relative to the list padding box.
    pub const ACTIVE_TAB_TOP: &str = "--active-tab-top";
    /// Active tab bottom offset relative to the list padding box.
    pub const ACTIVE_TAB_BOTTOM: &str = "--active-tab-bottom";
    /// Active tab width.
    pub const ACTIVE_TAB_WIDTH: &str = "--active-tab-width";
    /// Active tab height.
    pub const ACTIVE_TAB_HEIGHT: &str = "--active-tab-height";
}
