//! Headless `Collapsible` primitive with MUI Base UI API parity.

pub mod context;
pub mod panel;
pub mod root;
pub mod trigger;

#[cfg(test)]
mod tests;

pub use context::{
    CollapsibleChangeReason, CollapsibleContext, CollapsibleState, PanelHiddenMode,
    format_panel_size_vars,
};
pub use panel::{Panel, PanelProps};
pub use root::{Root, RootProps};
pub use trigger::{Trigger, TriggerProps};

/// Backward-compatibility alias matching prior `adoreka-headless` naming.
pub use panel::{Panel as Content, PanelProps as ContentProps};

/// Canonical `data-*` attribute names matching MUI Base UI `Collapsible`.
pub mod data_attrs {
    pub const OPEN: &str = "data-open";
    pub const CLOSED: &str = "data-closed";
    pub const PANEL_OPEN: &str = "data-panel-open";
    pub const DISABLED: &str = "data-disabled";
    pub const STARTING_STYLE: &str = "data-starting-style";
    pub const ENDING_STYLE: &str = "data-ending-style";
}

/// Canonical CSS custom property names matching MUI Base UI `Collapsible.Panel`.
pub mod css_vars {
    pub const PANEL_HEIGHT: &str = "--collapsible-panel-height";
    pub const PANEL_WIDTH: &str = "--collapsible-panel-width";
}
