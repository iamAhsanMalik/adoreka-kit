//! Shared reactive context, tri-state enum, and pure helpers for `primitives::checkbox`.

use dioxus::prelude::*;

/// Data attribute names emitted by the checkbox primitive.
pub mod data_attrs {
    /// Present when the checkbox is checked.
    pub const CHECKED: &str = "data-checked";
    /// Present when the checkbox is unchecked.
    pub const UNCHECKED: &str = "data-unchecked";
    /// Present when the checkbox is indeterminate.
    pub const INDETERMINATE: &str = "data-indeterminate";
    /// Present when the checkbox is disabled.
    pub const DISABLED: &str = "data-disabled";
    /// Present when the checkbox is read-only.
    pub const READONLY: &str = "data-readonly";
    /// Present when the checkbox is required.
    pub const REQUIRED: &str = "data-required";
    /// Present when the checkbox represents a parent group controller.
    pub const PARENT: &str = "data-parent";
}

/// Tri-state value of a checkbox control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Checkbox is checked (`aria-checked="true"`).
    Checked,
    /// Checkbox is unchecked (`aria-checked="false"`).
    #[default]
    Unchecked,
    /// Checkbox is in a mixed/indeterminate state (`aria-checked="mixed"`).
    Indeterminate,
}

impl CheckboxState {
    /// Returns the WAI-ARIA `aria-checked` attribute value.
    #[must_use]
    pub const fn as_aria(self) -> &'static str {
        match self {
            Self::Checked => "true",
            Self::Unchecked => "false",
            Self::Indeterminate => "mixed",
        }
    }

    /// Returns the `data-state` attribute value.
    #[must_use]
    pub const fn as_state(self) -> &'static str {
        match self {
            Self::Checked => "checked",
            Self::Unchecked => "unchecked",
            Self::Indeterminate => "indeterminate",
        }
    }

    /// Returns `true` when the state is [`Self::Checked`].
    #[must_use]
    pub const fn is_checked(self) -> bool {
        matches!(self, Self::Checked)
    }

    /// Returns `true` when the state is [`Self::Indeterminate`].
    #[must_use]
    pub const fn is_indeterminate(self) -> bool {
        matches!(self, Self::Indeterminate)
    }

    /// Returns the next state after user activation.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Checked => Self::Unchecked,
            Self::Unchecked | Self::Indeterminate => Self::Checked,
        }
    }
}

/// Reason why the checkbox state changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckboxChangeReason {
    /// User clicked the checkbox control.
    Click,
    /// User activated the checkbox via keyboard.
    Keyboard,
    /// State changed programmatically.
    Programmatic,
}

/// Immutable snapshot of checkbox state and interaction flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckboxSnapshot {
    /// Resolved tri-state value.
    pub state: CheckboxState,
    /// Whether interaction is disabled.
    pub disabled: bool,
    /// Whether the checkbox is read-only.
    pub read_only: bool,
    /// Whether the checkbox is required.
    pub required: bool,
    /// Whether the checkbox acts as a parent group toggle.
    pub parent: bool,
}

impl CheckboxSnapshot {
    /// Returns the next [`CheckboxState`] if interactive, or `None` when disabled/read-only.
    #[must_use]
    pub const fn next_state(self) -> Option<CheckboxState> {
        if self.disabled || self.read_only { None } else { Some(self.state.toggle()) }
    }
}

/// Hidden form input rendering plan derived from checkbox state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiddenInputPlan {
    /// Do not submit a hidden fallback value.
    None,
    /// Submit the explicit `unchecked_value` when unchecked.
    UncheckedFallback {
        /// HTML form field name.
        name: String,
        /// Value submitted when unchecked.
        value: String,
    },
}

/// Determines whether a hidden unchecked fallback input should be rendered.
#[must_use]
pub fn resolve_hidden_input(
    name: Option<&str>,
    unchecked_value: Option<&str>,
    snapshot: CheckboxSnapshot,
) -> HiddenInputPlan {
    let Some(field_name) = name.filter(|n| !n.is_empty()) else {
        return HiddenInputPlan::None;
    };
    let Some(fallback) = unchecked_value else {
        return HiddenInputPlan::None;
    };
    if snapshot.disabled || snapshot.state.is_checked() {
        return HiddenInputPlan::None;
    }
    HiddenInputPlan::UncheckedFallback {
        name: field_name.to_owned(),
        value: fallback.to_owned(),
    }
}

/// Shared reactive state provided by [`super::Root`] to [`super::Indicator`].
#[derive(Clone, Copy)]
pub struct CheckboxContext {
    pub(crate) snapshot: Signal<CheckboxSnapshot>,
}
