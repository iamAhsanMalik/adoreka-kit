//! Headless UI primitives for Dioxus `0.8` (opt-in styling via the `ui-styled` feature).
//!
//! Reserved for `adoreka-headless` (and opt-in `adoreka-components` styling) once published to
//! crates.io so `adoreka-kit` remains 100% crates.io-publishable with zero git dependencies.

/// Upstream repository tracking the Dioxus `0.8` UI components pillar.
pub const UPSTREAM_REPO: &str = "https://github.com/iamAhsanMalik/dioxus-ui";

/// `true` when the opt-in `ui-styled` design-system layer is compiled in.
pub const IS_STYLED: bool = cfg!(feature = "ui-styled");
