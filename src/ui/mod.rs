//! Headless WAI-ARIA UI primitives for Dioxus `0.8` (opt-in styling via `ui-styled`).
//!
//! Backed by the standalone `adoreka-headless` crate (`adoreka-attributes` proc macro +
//! typed `wasm32` `web_sys` DOM guards + zero `document::eval`).

#[cfg(feature = "ui-styled")]
pub use adoreka_components as components;
pub use adoreka_headless as headless;
pub use adoreka_headless::*;

/// `true` when the opt-in `ui-styled` design-system layer is compiled in.
pub const IS_STYLED: bool = cfg!(feature = "ui-styled");
