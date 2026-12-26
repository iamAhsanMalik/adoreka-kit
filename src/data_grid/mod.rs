//! Headless virtualized Data Grid for Dioxus `0.8` (opt-in styling via `data-grid-styled`).
//!
//! Reserved for the standalone `adoreka-grid` crate.

/// Roadmap milestone tracking the Data Grid pillar.
pub const ROADMAP_URL: &str = "https://github.com/iamAhsanMalik/adoreka-kit/blob/main/ROADMAP.md";

/// `true` when the opt-in `data-grid-styled` design-system layer is compiled in.
pub const IS_STYLED: bool = cfg!(feature = "data-grid-styled");
