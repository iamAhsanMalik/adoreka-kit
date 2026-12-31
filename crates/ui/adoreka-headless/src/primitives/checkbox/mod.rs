//! Accessible compound `Checkbox` primitive.
//!
//! Provides compound parts [`Root`] and [`Indicator`], tri-state (`checked`,
//! `unchecked`, `indeterminate`) ARIA and `data-*` attribute derivation, and
//! native HTML form participation via visually hidden inputs.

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

/// Presence-only `data-*` attribute names for `Checkbox`.
pub mod data_attrs {
    /// Present when the checkbox is checked (and not indeterminate).
    pub const CHECKED: &str = "data-checked";
    /// Present when the checkbox is unchecked (and not indeterminate).
    pub const UNCHECKED: &str = "data-unchecked";
    /// Present when the checkbox is in an indeterminate (`mixed`) state.
    pub const INDETERMINATE: &str = "data-indeterminate";
    /// Present when the checkbox is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present when the checkbox is read-only.
    pub const READONLY: &str = "data-readonly";
    /// Present when the checkbox is required for form submission.
    pub const REQUIRED: &str = "data-required";
    /// Present on the root of a parent (select-all) checkbox.
    pub const PARENT: &str = "data-parent";
}
