//! Shared state, context, `data-*` attribute constants, and pure helpers for `Switch`.

use dioxus::prelude::*;
use keyboard_types::NamedKey;

/// Canonical `data-*` attribute names for `Switch`.
pub mod data_attrs {
    /// Present when the switch is checked (`true`).
    pub const CHECKED: &str = "data-checked";
    /// Present when the switch is unchecked (`false`).
    pub const UNCHECKED: &str = "data-unchecked";
    /// Present when the switch is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present when the switch is read-only.
    pub const READONLY: &str = "data-readonly";
    /// Present when the switch is required.
    pub const REQUIRED: &str = "data-required";
}

/// Visually hidden inline style for the native form submission `<input>`.
pub const HIDDEN_INPUT_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;\
overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;pointer-events:none;";

/// Reason associated with a `Switch` checked-state change event.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchChangeReason {
    /// Default toggle reason.
    #[default]
    None,
}

impl SwitchChangeReason {
    /// Returns the canonical string representation for this reason.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
        }
    }
}

/// Derived visual and interaction state shared between [`super::Root`] and [`super::Thumb`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SwitchState {
    /// Whether the switch is currently on.
    pub checked: bool,
    /// Whether user interaction is ignored.
    pub disabled: bool,
    /// Whether the user cannot change the state while keeping focusability.
    pub read_only: bool,
    /// Whether the switch must be checked before form submission.
    pub required: bool,
}

impl SwitchState {
    /// Returns `true` when user interaction is allowed to toggle the switch.
    #[must_use]
    pub const fn can_toggle(self) -> bool {
        !self.disabled && !self.read_only
    }

    /// Returns the toggled target value if toggling is permitted.
    #[must_use]
    pub const fn next_checked(self) -> Option<bool> {
        if self.can_toggle() { Some(!self.checked) } else { None }
    }

    /// Returns the `tabindex` value for non-native button roots (`<span>`).
    #[must_use]
    pub const fn tab_index(self) -> i32 {
        if self.disabled { -1 } else { 0 }
    }

    /// Returns `Some("true")` when disabled.
    #[must_use]
    pub const fn aria_disabled(self) -> Option<&'static str> {
        if self.disabled { Some("true") } else { None }
    }

    /// Returns `Some("true")` when read-only.
    #[must_use]
    pub const fn aria_readonly(self) -> Option<&'static str> {
        if self.read_only { Some("true") } else { None }
    }

    /// Returns `Some("true")` when required.
    #[must_use]
    pub const fn aria_required(self) -> Option<&'static str> {
        if self.required { Some("true") } else { None }
    }
}

/// Shared context provided by [`super::Root`] and consumed by [`super::Thumb`].
#[derive(Copy, Clone)]
pub struct SwitchCtx {
    /// Reactive snapshot of the current switch state.
    pub state: Memo<SwitchState>,
    /// Resolved DOM id of the root element.
    pub control_id: Signal<String>,
}

/// Resolves the form submission value when the switch is checked (defaults to `"on"`).
#[must_use]
pub fn resolve_form_value(value: Option<&str>) -> &str {
    value.unwrap_or("on")
}

/// Returns `true` when a companion `<input type="hidden">` should submit `unchecked_value`.
#[must_use]
pub fn should_render_unchecked_input(
    name: Option<&str>,
    unchecked_value: Option<&str>,
    state: SwitchState,
) -> bool {
    name.is_some() && unchecked_value.is_some() && !state.checked && !state.disabled
}

/// Returns `true` if the pressed key (`Space` or `Enter`) should toggle the switch.
#[must_use]
pub fn is_toggle_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter)) || matches!(key, Key::Character(ch) if ch == " ")
}
