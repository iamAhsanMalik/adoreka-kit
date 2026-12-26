//! Roving-tabindex keyboard navigation math shared across composite widgets.

/// Axis orientation for roving focus and ARIA `aria-orientation` attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Left/right arrow navigation (`"horizontal"`).
    #[default]
    Horizontal,
    /// Up/down arrow navigation (`"vertical"`).
    Vertical,
}

impl Orientation {
    /// Returns the ARIA / `data-orientation` string value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Computes the next focused index inside a composite widget of length `count`.
///
/// Wraps around edges when `roving_loop` is `true`, otherwise clamps to `0..count`.
pub const fn roving_next_index(
    current: usize,
    count: usize,
    delta: isize,
    roving_loop: bool,
) -> usize {
    if count == 0 {
        return 0;
    }
    let last = count - 1;
    let cur = if current > last { last } else { current };
    if delta > 0 {
        if cur == last { if roving_loop { 0 } else { last } } else { cur + 1 }
    } else if delta < 0 {
        if cur == 0 { if roving_loop { last } else { 0 } } else { cur - 1 }
    } else {
        cur
    }
}
