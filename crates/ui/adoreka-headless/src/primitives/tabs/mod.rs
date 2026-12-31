//! Headless Tabs primitive with WAI-ARIA roving tabindex, indicator metrics, and panel wiring.

mod context;
mod indicator;
mod list;
mod panel;
mod root;
mod tab;

#[cfg(test)]
mod tests;

pub use context::{ActivationDirection, TabsChangeReason, TabsState, css_vars, data_attrs};
pub use indicator::{Indicator, IndicatorProps};
pub use list::{List, ListProps};
pub use panel::{Panel, Panel as Content, PanelProps, PanelProps as ContentProps};
pub use root::{Root, RootProps};
pub use tab::{Tab, Tab as Trigger, TabProps, TabProps as TriggerProps};
