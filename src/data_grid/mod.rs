//! Headless virtualized Data Grid for Dioxus `0.8` (opt-in styling via `data-grid-styled`).
//!
//! Backed by the standalone `adoreka-grid` crate (`adoreka-grid-core` engine + 21 compound RSX
//! parts + `use_data_grid` hook + optional layered CSS).

pub use adoreka_grid::*;

/// `true` when the opt-in `data-grid-styled` design-system layer is compiled in.
pub const IS_STYLED: bool = cfg!(feature = "data-grid-styled");
