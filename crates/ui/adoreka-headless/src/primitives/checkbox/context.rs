//! Shared state, reason enums, and pure derivation helpers for `Checkbox`.

use dioxus::prelude::*;

/// Reason reported in [`crate::core::events::ChangeEventDetails`] when a change is requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxChangeReason {
    /// Triggered directly by user interaction or unspecified change.
    #[default]
    None,
    /// Triggered programmatically by a parent checkbox group coordinator.
    GroupChange,
    /// Triggered by a native form reset event.
    FormReset,
}

/// Mutually exclusive visual state for CSS `data-*` attributes and indicator visibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckboxVisualState {
    Checked,
    Unchecked,
    Indeterminate,
}

/// Resolved snapshot of a checkbox's interactive and form state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CheckboxState {
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub parent: bool,
}

impl CheckboxState {
    /// Resolves the mutually exclusive visual state (`indeterminate` takes precedence).
    #[must_use]
    pub const fn visual_state(self) -> CheckboxVisualState {
        if self.indeterminate {
            CheckboxVisualState::Indeterminate
        } else if self.checked {
            CheckboxVisualState::Checked
        } else {
            CheckboxVisualState::Unchecked
        }
    }

    /// Value for the `aria-checked` attribute (`"true"`, `"false"`, or `"mixed"`).
    #[must_use]
    pub const fn aria_checked(self) -> &'static str {
        match self.visual_state() {
            CheckboxVisualState::Indeterminate => "mixed",
            CheckboxVisualState::Checked => "true",
            CheckboxVisualState::Unchecked => "false",
        }
    }

    /// Whether `data-checked` should be present.
    #[must_use]
    pub const fn is_data_checked(self) -> bool {
        matches!(self.visual_state(), CheckboxVisualState::Checked)
    }

    /// Whether `data-unchecked` should be present.
    #[must_use]
    pub const fn is_data_unchecked(self) -> bool {
        matches!(self.visual_state(), CheckboxVisualState::Unchecked)
    }

    /// Whether [`super::Indicator`] should remain mounted in the DOM.
    #[must_use]
    pub const fn should_mount_indicator(self, keep_mounted: bool) -> bool {
        keep_mounted || self.checked || self.indeterminate
    }

    /// Whether user interaction can toggle this checkbox.
    #[must_use]
    pub const fn is_interactive(self) -> bool {
        !self.disabled && !self.read_only
    }

    /// Computes the next `checked` value for a click or Space activation.
    #[must_use]
    pub const fn next_checked_on_toggle(self) -> bool {
        if self.indeterminate { true } else { !self.checked }
    }
}

/// Plan describing which hidden native form inputs [`super::Root`] should render.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiddenInputPlan {
    /// Do not render any hidden inputs (no `name` attribute provided).
    None,
    /// Render the hidden `<input type="checkbox">` with `name` and effective `value`.
    CheckboxOnly { name: String, value: String },
    /// Render the hidden checkbox plus a companion `<input type="hidden">` for `unchecked_value`.
    CheckboxAndUnchecked { name: String, value: String, unchecked_value: String },
}

/// Resolves the hidden native input configuration for HTML form submission.
#[must_use]
pub fn resolve_hidden_input(
    name: Option<&str>,
    value: Option<&str>,
    unchecked_value: Option<&str>,
    state: CheckboxState,
) -> HiddenInputPlan {
    let Some(name_str) = name else {
        return HiddenInputPlan::None;
    };
    let effective_value = value.unwrap_or("on").to_owned();
    let should_emit_unchecked = !state.checked && !state.indeterminate && !state.disabled;

    if should_emit_unchecked
        && let Some(off_value) = unchecked_value
    {
        return HiddenInputPlan::CheckboxAndUnchecked {
            name: name_str.to_owned(),
            value: effective_value,
            unchecked_value: off_value.to_owned(),
        };
    }

    HiddenInputPlan::CheckboxOnly { name: name_str.to_owned(), value: effective_value }
}

/// Reactive context provided by [`super::Root`] and consumed by [`super::Indicator`].
#[derive(Clone, Copy, PartialEq)]
pub struct CheckboxContext {
    pub state: Memo<CheckboxState>,
}
