//! Shared state, context, and pure helpers for `Switch`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::events::push_flag_attr;

use super::data_attrs;

/// Visually hidden inline style for native HTML form submission inputs.
pub const HIDDEN_INPUT_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;\
overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;pointer-events:none;";

/// Reason passed inside `ChangeEventDetails` when checked state changes.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchChangeReason {
    #[default]
    None,
}

impl SwitchChangeReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
        }
    }
}

/// Visual and interaction state shared between [`super::Root`] and [`super::Thumb`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SwitchState {
    pub checked: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub required: bool,
}

impl SwitchState {
    #[must_use]
    pub const fn can_toggle(self) -> bool {
        !self.disabled && !self.read_only
    }

    #[must_use]
    pub const fn next_checked(self) -> Option<bool> {
        if self.can_toggle() { Some(!self.checked) } else { None }
    }
}

/// Shared context provided by [`super::Root`].
#[derive(Copy, Clone)]
pub struct SwitchContext {
    pub state: Memo<SwitchState>,
}

/// Appends Base UI presence-only `data-*` attributes for [`SwitchState`].
pub fn push_switch_data_attrs(attrs: &mut Vec<Attribute>, state: SwitchState) {
    push_flag_attr(attrs, data_attrs::CHECKED, state.checked);
    push_flag_attr(attrs, data_attrs::UNCHECKED, !state.checked);
    push_flag_attr(attrs, data_attrs::DISABLED, state.disabled);
    push_flag_attr(attrs, data_attrs::READONLY, state.read_only);
    push_flag_attr(attrs, data_attrs::REQUIRED, state.required);
}

/// Resolves the submitted form value when checked (HTML default: `"on"`).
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

/// Returns `true` for keys that toggle a WAI-ARIA switch (`Space` or `Enter`).
#[must_use]
pub fn is_toggle_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter)) || matches!(key, Key::Character(c) if c == " ")
}
