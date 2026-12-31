//! Headless `Checkbox` primitive with MUI Base UI API parity (tri-state + forms).

pub mod context;
pub mod indicator;
pub mod root;

#[cfg(test)]
mod tests;

pub use context::{
    CheckboxChangeReason, CheckboxContext, CheckboxState, CheckboxVisualState, HiddenInputPlan,
    resolve_hidden_input,
};
pub use indicator::{Indicator, IndicatorProps};
pub use root::{Root, RootProps};

/// Canonical presence-only `data-*` attribute names matching MUI Base UI `Checkbox`.
pub mod data_attrs {
    pub const CHECKED: &str = "data-checked";
    pub const UNCHECKED: &str = "data-unchecked";
    pub const INDETERMINATE: &str = "data-indeterminate";
    pub const DISABLED: &str = "data-disabled";
    pub const READONLY: &str = "data-readonly";
    pub const REQUIRED: &str = "data-required";
    pub const PARENT: &str = "data-parent";
}
