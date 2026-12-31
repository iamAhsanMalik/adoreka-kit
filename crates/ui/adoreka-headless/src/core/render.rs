//! Shared rendering enums (`TransitionStatus`, `HeadingLevel`) for headless primitives.

/// Enter/exit transition phase mirroring MUI Base UI `TransitionStatus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TransitionStatus {
    /// Element just mounted and is entering (`data-starting-style`).
    Starting,
    /// Element is open and settled.
    Idle,
    /// Element is playing its exit transition (`data-ending-style`).
    Ending,
    /// Element is closed or unmounted.
    #[default]
    Undefined,
}

impl TransitionStatus {
    /// Returns `(starting, ending)` booleans for `data-starting-style` and `data-ending-style`.
    #[must_use]
    pub const fn style_flags(self) -> (bool, bool) {
        match self {
            Self::Starting => (true, false),
            Self::Ending => (false, true),
            Self::Idle | Self::Undefined => (false, false),
        }
    }
}

/// Configurable HTML heading level (`<h1>`..`<h6>`) for accessible header primitives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeadingLevel {
    /// `<h1>`
    H1,
    /// `<h2>`
    H2,
    /// `<h3>` (Base UI default for `Accordion.Header`)
    #[default]
    H3,
    /// `<h4>`
    H4,
    /// `<h5>`
    H5,
    /// `<h6>`
    H6,
}
