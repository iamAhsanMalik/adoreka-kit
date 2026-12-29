//! Headless WAI-ARIA UI primitives for Dioxus `0.8` (100% pure headless, zero bundled CSS).
//!
//! Backed by the standalone `adoreka-headless` crate (`adoreka-attributes` proc macro +
//! typed `wasm32` `web_sys` DOM guards + zero `document::eval`).

pub use adoreka_headless as headless;
pub use adoreka_headless::*;
