//! Shared configuration enums and reactive context for `search_field` primitives.

use dioxus::prelude::*;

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

#[derive(Clone, Copy)]
pub(crate) struct SearchFieldCtx {
    pub query: Memo<String>,
    pub set_query: Callback<String>,
    pub open: Signal<bool>,
    pub disabled: ReadSignal<bool>,
    pub list_id: Signal<String>,
}
