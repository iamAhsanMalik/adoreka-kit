//! Shared state, pure transition logic, and context types for `Accordion`.

use dioxus::prelude::*;

use crate::core::events::ChangeEventDetails;
use crate::core::render::TransitionStatus;
use crate::core::{Orientation, RovingState};

/// Reason an accordion item expanded or collapsed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccordionChangeReason {
    /// Toggled by pressing [`super::Trigger`] (click, Enter, or Space).
    TriggerPress,
    /// Programmatic or unspecified change.
    #[default]
    None,
}

impl AccordionChangeReason {
    /// Returns the kebab-case reason string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TriggerPress => "trigger-press",
            Self::None => "none",
        }
    }
}

/// Snapshot of [`super::Root`] state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionRootState {
    pub value: Vec<String>,
    pub disabled: bool,
    pub multiple: bool,
    pub collapsible: bool,
    pub orientation: Orientation,
}

/// Snapshot of [`super::Item`], [`super::Header`], and [`super::Trigger`] state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionItemState {
    pub open: bool,
    pub hidden: bool,
    pub index: usize,
    pub disabled: bool,
    pub value: Vec<String>,
    pub orientation: Orientation,
}

/// Snapshot of [`super::Panel`] state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionPanelState {
    pub transition_status: TransitionStatus,
    pub open: bool,
    pub hidden: bool,
    pub index: usize,
    pub disabled: bool,
    pub value: Vec<String>,
    pub orientation: Orientation,
}

/// Computes the next open-values list for a toggle action.
#[must_use]
pub fn compute_next_value(
    current: &[String],
    item_value: &str,
    multiple: bool,
    collapsible: bool,
    disabled: bool,
) -> Option<Vec<String>> {
    if disabled {
        return None;
    }
    let is_open = current.iter().any(|v| v == item_value);
    if is_open {
        if !multiple && !collapsible {
            return None;
        }
        return Some(current.iter().filter(|v| v.as_str() != item_value).cloned().collect());
    }
    if multiple {
        let mut next = current.to_vec();
        next.push(item_value.to_owned());
        Some(next)
    } else {
        Some(vec![item_value.to_owned()])
    }
}

/// Resolved DOM mounting and `hidden` attribute state for [`super::Panel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelVisibility {
    pub should_render: bool,
    pub hidden_attr: Option<&'static str>,
}

/// Resolves panel visibility (`hidden_until_found` overrides `keep_mounted`).
#[must_use]
pub const fn resolve_panel_visibility(
    is_open: bool,
    is_animating: bool,
    keep_mounted: bool,
    hidden_until_found: bool,
) -> PanelVisibility {
    if is_open || is_animating {
        return PanelVisibility { should_render: true, hidden_attr: None };
    }
    if hidden_until_found {
        return PanelVisibility { should_render: true, hidden_attr: Some("until-found") };
    }
    if keep_mounted {
        return PanelVisibility { should_render: true, hidden_attr: Some("") };
    }
    PanelVisibility { should_render: false, hidden_attr: None }
}

/// Builds Blitz-safe inline CSS variable declarations for [`super::Panel`].
#[must_use]
pub fn panel_css_vars(is_open: bool) -> String {
    let size = if is_open { "auto" } else { "0px" };
    format!("{}: {size}; {}: {size};", super::css_vars::PANEL_HEIGHT, super::css_vars::PANEL_WIDTH)
}

/// Shared context provided by [`super::Root`].
#[derive(Clone, Copy)]
pub struct AccordionContext {
    pub value: Memo<Vec<String>>,
    pub set_value: Callback<Vec<String>>,
    pub multiple: ReadSignal<bool>,
    pub allow_multiple_open: ReadSignal<bool>,
    pub collapsible: ReadSignal<bool>,
    pub disabled: ReadSignal<bool>,
    pub keep_mounted: ReadSignal<bool>,
    pub hidden_until_found: ReadSignal<bool>,
    pub horizontal: ReadSignal<bool>,
    pub orientation: ReadSignal<Orientation>,
    pub roving_loop: ReadSignal<bool>,
    pub roving: RovingState,
    pub on_value_change: Callback<(Vec<String>, ChangeEventDetails<AccordionChangeReason>)>,
    pub item_counter: Signal<usize>,
}

impl AccordionContext {
    /// Returns effective multiple-open mode.
    #[must_use]
    pub fn is_multiple(&self) -> bool {
        (self.multiple)() || (self.allow_multiple_open)()
    }

    /// Returns effective orientation (`horizontal: true` overrides `orientation`).
    #[must_use]
    pub fn effective_orientation(&self) -> Orientation {
        if (self.horizontal)() { Orientation::Horizontal } else { (self.orientation)() }
    }

    /// Allocates a sequential index for a mounted [`super::Item`].
    pub fn next_item_index(&mut self) -> usize {
        let idx = *self.item_counter.peek();
        self.item_counter.set(idx.saturating_add(1));
        idx
    }

    /// Opens `item_value` during uncontrolled initialization (`default_open`).
    pub fn init_default_open(&self, item_value: &str) {
        let current = self.value.peek().clone();
        if current.iter().any(|v| v == item_value) {
            return;
        }
        if self.is_multiple() || current.is_empty() {
            let mut next = current;
            next.push(item_value.to_owned());
            self.set_value.call(next);
        }
    }

    /// Requests toggling `item_value`, honoring `ChangeEventDetails::cancel()`.
    pub fn toggle_item(
        &self,
        item_value: &str,
        item_disabled: bool,
        reason: AccordionChangeReason,
        on_open_change: Callback<(bool, ChangeEventDetails<AccordionChangeReason>)>,
    ) {
        let current = (self.value)();
        let Some(next) = compute_next_value(
            &current,
            item_value,
            self.is_multiple(),
            (self.collapsible)(),
            (self.disabled)() || item_disabled,
        ) else {
            return;
        };

        let next_open = next.iter().any(|v| v == item_value);
        let item_details = ChangeEventDetails::new(reason);
        on_open_change.call((next_open, item_details.clone()));
        if item_details.is_canceled() {
            return;
        }

        let root_details = ChangeEventDetails::new(reason);
        self.on_value_change.call((next.clone(), root_details.clone()));
        if root_details.is_canceled() {
            return;
        }

        self.set_value.call(next);
    }
}

/// Shared context provided by [`super::Item`].
#[derive(Clone, Copy)]
pub struct AccordionItemContext {
    pub value: Signal<String>,
    pub index: usize,
    pub disabled: ReadSignal<bool>,
    pub trigger_id: Signal<String>,
    pub panel_id: Signal<String>,
    pub on_trigger_click: Callback<()>,
    pub on_open_change: Callback<(bool, ChangeEventDetails<AccordionChangeReason>)>,
}

impl AccordionItemContext {
    #[must_use]
    pub fn is_open(&self, root: &AccordionContext) -> bool {
        let val = self.value.read();
        root.value.read().iter().any(|v| v == val.as_str())
    }

    #[must_use]
    pub fn is_disabled(&self, root: &AccordionContext) -> bool {
        (root.disabled)() || (self.disabled)()
    }
}
