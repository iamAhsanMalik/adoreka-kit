//! Headless Collapsible primitive with controlled/uncontrolled open state and panel ARIA wiring.

mod context;
mod panel;
mod root;
mod trigger;

#[cfg(test)]
mod tests;

pub use context::{CollapsibleChangeReason, CollapsibleState, css_vars, data_attrs};
pub use panel::{Panel, Panel as Content, PanelProps, PanelProps as ContentProps};
pub use root::{Root, RootProps};
pub use trigger::{Trigger, TriggerProps};
