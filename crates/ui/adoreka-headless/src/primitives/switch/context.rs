//! Shared reactive context, state snapshot, and pure helpers for `primitives::switch`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

/// Data attribute names emitted by the switch primitive.
pub mod data_attrs {
    /// Present when the switch is checked.
    pub const CHECKED: &str = "data-checked";
    /// Present when the switch is unchecked.
    pub const UNCHECKED: &str = "data-unchecked";
    /// Present when the switch is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present when the switch is read-only.
    pub const READONLY: &str = "data-readonly";
    /// Present when the switch is required for form submission.
    pub const REQUIRED: &str = "data-required";
}

/// Reason why the switch checked state changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwitchChangeReason {
    /// User clicked the switch control.
    Click,
    /// User pressed Space or Enter on the switch control.
    Keyboard,
    /// State changed programmatically.
    Programmatic,
}

/// Immutable snapshot of the switch state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchState {
    /// Whether the switch is currently on.
    pub checked: bool,
    /// Whether interaction is disabled.
    pub disabled: bool,
    /// Whether the switch is read-only.
    pub read_only: bool,
    /// Whether the switch is required.
    pub required: bool,
}

impl SwitchState {
    /// Returns `"checked"` or `"unchecked"` for `data-state`.
    #[must_use]
    pub const fn data_state(self) -> &'static str {
        if self.checked { "checked" } else { "unchecked" }
    }

    /// Returns the next checked value if interactive, or `None` when disabled/read-only.
    #[must_use]
    pub const fn next_checked(self) -> Option<bool> {
        if self.disabled || self.read_only { None } else { Some(!self.checked) }
    }

    /// Returns `"0"` when focusable, or `"-1"` when disabled.
    #[must_use]
    pub const fn tab_index_str(self) -> &'static str {
        if self.disabled { "-1" } else { "0" }
    }
}

/// Resolves the submitted form value when the switch is checked.
#[must_use]
pub fn resolve_form_value(explicit: Option<&str>) -> &str {
    explicit.filter(|v| !v.is_empty()).unwrap_or("on")
}

/// Returns whether a hidden unchecked fallback input should be rendered.
#[must_use]
pub fn should_render_unchecked_input(
    name: Option<&str>,
    unchecked_value: Option<&str>,
    state: SwitchState,
) -> bool {
    name.is_some_and(|n| !n.is_empty())
        && unchecked_value.is_some()
        && !state.checked
        && !state.disabled
}

/// Returns `true` for keys that toggle a switch (`Enter` or `Space`).
#[must_use]
pub fn is_toggle_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter))
        || matches!(key, Key::Character(ch) if ch == " ")
}

/// Shared reactive state provided by [`super::Root`] to [`super::Thumb`].
#[derive(Clone, Copy)]
pub struct SwitchContext {
    pub(crate) state: Signal<SwitchState>,
}
