//! Accessible compound `Switch` primitive.
//!
//! Renders an on/off toggle (`role="switch"`) with optional native HTML form
//! submission via a visually hidden checkbox `<input>`.

pub mod context;
pub mod root;
pub mod thumb;

#[cfg(test)]
mod tests;

pub use context::{
    SwitchChangeReason, SwitchCtx, SwitchState, data_attrs, is_toggle_key, resolve_form_value,
    should_render_unchecked_input,
};
pub use root::{Root, RootProps};
pub use thumb::{Thumb, ThumbProps};
