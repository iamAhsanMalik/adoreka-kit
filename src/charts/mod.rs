//! Pure-Rust SVG & `Canvas2D` charts, financial indicators, and 177-country `WorldMap`.
//!
//! Re-exported directly from [`adoreka_charts`] when the `charts` (or `charts-full`) feature is
//! active.

/// Compile-time flag indicating whether opt-in styled chart CSS is enabled.
pub const IS_STYLED: bool = cfg!(feature = "charts-styled");

pub use adoreka_charts::*;
