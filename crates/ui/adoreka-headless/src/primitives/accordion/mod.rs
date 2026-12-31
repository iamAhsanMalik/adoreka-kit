//! Headless `Accordion` primitive with MUI Base UI parity and Dioxus 0.8 ergonomics.

pub mod context;
pub mod header;
pub mod item;
pub mod panel;
pub mod root;
pub mod trigger;

#[cfg(test)]
mod tests;

pub use context::{
    AccordionChangeReason, AccordionContext, AccordionItemContext, AccordionItemState,
    AccordionPanelState, AccordionRootState,
};
pub use header::{Header, HeaderProps};
pub use item::{Item, ItemProps};
pub use panel::{Panel, PanelProps};
pub use root::{Root, RootProps};
pub use trigger::{Trigger, TriggerProps};

/// Backward-compatibility alias matching prior `adoreka-headless` naming.
pub use panel::{Panel as Content, PanelProps as ContentProps};

/// Canonical `data-*` attribute names matching MUI Base UI `Accordion`.
pub mod data_attrs {
    /// Present on `Item`, `Header`, and `Panel` when expanded.
    pub const OPEN: &str = "data-open";
    /// Present on `Trigger` when its associated panel is expanded.
    pub const PANEL_OPEN: &str = "data-panel-open";
    /// Present when the accordion or item is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Zero-based item index.
    pub const INDEX: &str = "data-index";
    /// Orientation token (`"vertical"` or `"horizontal"`).
    pub const ORIENTATION: &str = "data-orientation";
    /// Present when the panel begins entering.
    pub const STARTING_STYLE: &str = "data-starting-style";
    /// Present when the panel is exiting.
    pub const ENDING_STYLE: &str = "data-ending-style";
}

/// Canonical CSS custom property names exposed on [`Panel`].
pub mod css_vars {
    /// Panel height variable (`auto` when open, `0px` when closed on Blitz fallback).
    pub const PANEL_HEIGHT: &str = "--accordion-panel-height";
    /// Panel width variable (`auto` when open, `0px` when closed on Blitz fallback).
    pub const PANEL_WIDTH: &str = "--accordion-panel-width";
}
