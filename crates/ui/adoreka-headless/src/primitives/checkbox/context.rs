//! Shared state, tri-state ARIA derivation, and form helpers for `Checkbox`.

use dioxus::prelude::*;

use crate::core::events::push_flag_attr;

use super::data_attrs;

/// Visually hidden inline style for native HTML form submission inputs.
pub const HIDDEN_INPUT_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;\
overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;pointer-events:none;";

/// Reason reported inside `ChangeEventDetails`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxChangeReason {
    #[default]
    None,
    GroupChange,
    FormReset,
}

/// Mutually exclusive visual state for CSS `data-*` attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckboxVisualState {
    Checked,
    Unchecked,
    Indeterminate,
}

/// Snapshot of checkbox interactive and form state.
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

    #[must_use]
    pub const fn aria_checked(self) -> &'static str {
        match self.visual_state() {
            CheckboxVisualState::Indeterminate => "mixed",
            CheckboxVisualState::Checked => "true",
            CheckboxVisualState::Unchecked => "false",
        }
    }

    #[must_use]
    pub const fn should_mount_indicator(self, keep_mounted: bool) -> bool {
        keep_mounted || self.checked || self.indeterminate
    }

    #[must_use]
    pub const fn is_interactive(self) -> bool {
        !self.disabled && !self.read_only
    }

    #[must_use]
    pub const fn next_checked_on_toggle(self) -> bool {
        if self.indeterminate { true } else { !self.checked }
    }
}

/// Appends Base UI presence-only `data-*` flags for [`CheckboxState`].
pub fn push_checkbox_data_attrs(
    attrs: &mut Vec<Attribute>,
    state: CheckboxState,
    include_parent: bool,
) {
    let vis = state.visual_state();
    push_flag_attr(attrs, data_attrs::CHECKED, vis == CheckboxVisualState::Checked);
    push_flag_attr(attrs, data_attrs::UNCHECKED, vis == CheckboxVisualState::Unchecked);
    push_flag_attr(attrs, data_attrs::INDETERMINATE, state.indeterminate);
    push_flag_attr(attrs, data_attrs::DISABLED, state.disabled);
    push_flag_attr(attrs, data_attrs::READONLY, state.read_only);
    push_flag_attr(attrs, data_attrs::REQUIRED, state.required);
    if include_parent {
        push_flag_attr(attrs, data_attrs::PARENT, state.parent);
    }
}

/// Plan describing hidden native `<input>` elements for HTML form submission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HiddenInputPlan {
    None,
    CheckboxOnly { name: String, value: String },
    CheckboxAndUnchecked { name: String, value: String, unchecked_value: String },
}

/// Resolves hidden native form input configuration.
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
    if !state.checked
        && !state.indeterminate
        && !state.disabled
        && let Some(off) = unchecked_value
    {
        return HiddenInputPlan::CheckboxAndUnchecked {
            name: name_str.to_owned(),
            value: effective_value,
            unchecked_value: off.to_owned(),
        };
    }
    HiddenInputPlan::CheckboxOnly { name: name_str.to_owned(), value: effective_value }
}

/// Reactive context provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct CheckboxContext {
    pub state: Memo<CheckboxState>,
}
