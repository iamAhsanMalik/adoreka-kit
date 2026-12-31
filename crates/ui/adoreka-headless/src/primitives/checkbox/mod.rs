//! Headless Checkbox primitive with tri-state ARIA semantics, form sync, and indicator subpart.

mod context;
mod indicator;
mod root;

#[cfg(test)]
mod tests;

pub use context::{
    CheckboxChangeReason, CheckboxSnapshot, CheckboxState, HiddenInputPlan, data_attrs,
    resolve_hidden_input,
};
pub use indicator::{Indicator, IndicatorProps};
pub use root::{Root, RootProps};
