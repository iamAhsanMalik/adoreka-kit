//! **Adoreka Kit** — the all-in-one, 100% pure headless, feature-gated UI, Charts, `WorldMap`,
//! and Data Grid toolkit for **Dioxus `0.8`**.
//!
//! Install a single dependency and enable only the pillars or fine-grained modules you need via
//! Cargo feature flags. Every library crate ships **zero CSS** and **zero theme assets**; style
//! the emitted semantic roles and `data-slot` attributes with Tailwind, your own CSS, or a
//! separate design-system crate:
//!
//! ```toml
//! [dependencies]
//! adoreka-kit = { version = "0.1", features = ["charts-full"] }
//! ```
//!
//! # Pillars
//!
//! - [`charts`] *(feature `charts`, `charts-full`, or any `charts-*` sub-feature)* — Headless
//!   pure-Rust SVG & `Canvas2D` charts, financial indicators, and 177-country 3D Globe / 2D Flat
//!   `WorldMap`.
//! - [`ui`] *(feature `ui`, `ui-full`, or any `ui-*` sub-feature)* — Headless Dioxus `0.8` UI
//!   primitives.
//! - [`data_grid`] *(feature `data-grid`, `data-grid-serde`, or `data-grid-full`)* — Headless
//!   virtualized Data Grid.
//! - [`prelude`] — Ergonomic re-exports for all enabled pillars.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(any(
    feature = "charts",
    feature = "charts-cartesian",
    feature = "charts-polar",
    feature = "charts-candlestick",
    feature = "charts-canvas",
    feature = "charts-world-map",
    feature = "charts-serde",
))]
pub mod charts;
#[cfg(feature = "data-grid")]
pub mod data_grid;
pub mod prelude;
#[cfg(any(
    feature = "ui",
    feature = "ui-core",
    feature = "ui-forms",
    feature = "ui-data",
    feature = "ui-media",
    feature = "ui-sound",
    feature = "ui-enterprise",
    feature = "ui-full",
))]
pub mod ui;

/// Crate version string of `adoreka-kit`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const CHARTS_ENABLED: bool = cfg!(any(
    feature = "charts",
    feature = "charts-cartesian",
    feature = "charts-polar",
    feature = "charts-candlestick",
    feature = "charts-canvas",
    feature = "charts-world-map",
    feature = "charts-serde",
));

const UI_ENABLED: bool = cfg!(any(
    feature = "ui",
    feature = "ui-core",
    feature = "ui-forms",
    feature = "ui-data",
    feature = "ui-media",
    feature = "ui-sound",
    feature = "ui-enterprise",
    feature = "ui-full",
));

/// Metadata describing an ecosystem pillar available in `adoreka-kit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PillarInfo {
    /// Cargo feature flag name (e.g. `"charts"`, `"ui"`, `"data-grid"`).
    pub feature: &'static str,
    /// Human-readable pillar title.
    pub name: &'static str,
    /// Backing standalone crate name.
    pub crate_name: &'static str,
    /// Whether this pillar's headless core is enabled in the current compilation.
    pub enabled: bool,
}

/// Returns compile-time metadata for every pillar in the Adoreka Kit umbrella.
pub const fn pillars() -> [PillarInfo; 3] {
    [
        PillarInfo {
            feature: "charts",
            name: "Charts & WorldMap",
            crate_name: "adoreka-charts",
            enabled: CHARTS_ENABLED,
        },
        PillarInfo {
            feature: "ui",
            name: "UI Components",
            crate_name: "adoreka-headless",
            enabled: UI_ENABLED,
        },
        PillarInfo {
            feature: "data-grid",
            name: "Data Grid",
            crate_name: "adoreka-grid",
            enabled: cfg!(feature = "data-grid"),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pillars_report_compile_time_features() {
        let list = pillars();
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].feature, "charts");
        assert_eq!(list[0].enabled, CHARTS_ENABLED);
        assert_eq!(list[1].feature, "ui");
        assert_eq!(list[1].enabled, UI_ENABLED);
        assert_eq!(list[2].feature, "data-grid");
        assert_eq!(list[2].enabled, cfg!(feature = "data-grid"));
    }

    #[test]
    fn version_is_non_empty() {
        assert_ne!(VERSION, "");
    }
}
