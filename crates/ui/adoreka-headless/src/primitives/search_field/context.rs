//! Shared configuration enums and reactive context for `search_field` primitives.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::dom;

/// Placement of an inline filter control relative to the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilterPosition {
    /// Leading edge before the text input.
    #[default]
    Start,
    /// Trailing edge after the text input.
    End,
}

impl FilterPosition {
    /// Returns the `data-filter-position` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Placement of the search icon inside the control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconPosition {
    /// Leading edge.
    #[default]
    Start,
    /// Trailing edge.
    End,
}

impl IconPosition {
    /// Returns the `data-icon-position` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Presentation style for search scope chips/selectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScopeStyle {
    /// Subtle pill inside the control.
    #[default]
    Inline,
    /// Segmented prefix control.
    Attached,
}

impl ScopeStyle {
    /// Returns the `data-scope-style` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Attached => "attached",
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct SearchOptionEntry {
    pub id: String,
    pub order: usize,
    pub value: String,
    pub on_select: Callback<String>,
}

#[derive(Clone, Copy)]
pub(crate) struct SearchFieldCtx {
    pub query: Memo<String>,
    pub set_query: Callback<String>,
    pub open: Signal<bool>,
    pub disabled: ReadSignal<bool>,
    pub list_id: Signal<String>,
    pub input_id: Signal<String>,
    pub input_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub dropdown_count: Signal<usize>,
    pub active_index: Signal<Option<usize>>,
    pub next_order: CopyValue<usize>,
    pub options: Signal<Vec<SearchOptionEntry>>,
}

impl SearchFieldCtx {
    pub(crate) fn close(mut self) {
        if *self.open.peek() {
            self.open.set(false);
        }
        if self.active_index.peek().is_some() {
            self.active_index.set(None);
        }
    }

    pub(crate) fn register_input_mounted(mut self, mounted: Rc<MountedData>) {
        if let Ok(mut slot) = self.input_mounted.try_write() {
            *slot = Some(mounted);
        }
    }

    pub(crate) fn focus_input(self) {
        let mounted = self.input_mounted.try_peek().ok().and_then(|g| g.clone());
        let id = self.input_id.peek().clone();
        dom::focus_mounted(mounted, &id);
    }

    pub(crate) fn alloc_order(mut self) -> usize {
        let next = self.next_order.peek().saturating_add(1);
        self.next_order.set(next);
        next
    }

    pub(crate) fn active_option_id(self) -> Option<String> {
        if !*self.open.read() {
            return None;
        }
        let idx = (*self.active_index.read())?;
        self.options.read().get(idx).map(|entry| entry.id.clone())
    }
}
