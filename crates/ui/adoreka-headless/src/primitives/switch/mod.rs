//! Headless `Switch` primitive with MUI Base UI API parity.

pub mod context;
pub mod root;
pub mod thumb;

#[cfg(test)]
mod tests;

pub use context::{
    SwitchChangeReason, SwitchContext, SwitchState, is_toggle_key, resolve_form_value,
    should_render_unchecked_input,
};
pub use root::{Root, RootProps};
pub use thumb::{Thumb, ThumbProps};

/// Canonical `data-*` attribute names matching MUI Base UI `Switch`.
pub mod data_attrs {
    pub const CHECKED: &str = "data-checked";
    pub const UNCHECKED: &str = "data-unchecked";
    pub const DISABLED: &str = "data-disabled";
    pub const READONLY: &str = "data-readonly";
    pub const REQUIRED: &str = "data-required";
}
