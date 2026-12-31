//! Headless Switch primitive with WAI-ARIA `role="switch"` semantics and form integration.

mod context;
mod root;
mod thumb;

#[cfg(test)]
mod tests;

pub use context::{SwitchChangeReason, SwitchState, data_attrs};
pub use root::{Root, RootProps};
pub use thumb::{Thumb, ThumbProps};
