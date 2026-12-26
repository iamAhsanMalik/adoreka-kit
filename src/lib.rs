//! **Adoreka Kit** — the all-in-one, headless-first, feature-gated UI, Charts, `WorldMap`,
//! and Data Grid toolkit for **Dioxus `0.8`**.
//!
//! Install a single dependency and enable only the pillars or fine-grained chart modules you need
//! via Cargo feature flags. Base features (`charts`, `charts-cartesian`, `charts-polar`,
//! `charts-candlestick`, `charts-canvas`, `charts-world-map`, `ui`, `data-grid`) are
//! **headless-first** with zero CSS overhead; opt into the Adoreka Design System via `styled`
//! (or `ui-styled` / `charts-styled` / `data-grid-styled`):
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
//! - [`ui`] *(feature `ui`, opt-in styling via `ui-styled`)* — Headless Dioxus `0.8` UI primitives.
//! - [`data_grid`] *(feature `data-grid`, opt-in styling via `data-grid-styled`)* — Headless
//!   virtualized Data Grid.
//! - [`styled`] *(feature `styled`)* — Opt-in Adoreka Design System layer contract.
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
#[cfg(feature = "styled")]
pub mod styled;
#[cfg(feature = "ui")]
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
    /// Whether the opt-in styled layer is enabled for this pillar.
    pub styled: bool,
}

/// Returns compile-time metadata for every pillar in the Adoreka Kit umbrella.
pub const fn pillars() -> [PillarInfo; 3] {
    [
        PillarInfo {
            feature: "charts",
            name: "Charts & WorldMap",
            crate_name: "adoreka-charts",
            enabled: CHARTS_ENABLED,
            styled: cfg!(feature = "charts-styled"),
        },
        PillarInfo {
            feature: "ui",
            name: "UI Components",
            crate_name: "adoreka-headless",
            enabled: cfg!(feature = "ui"),
            styled: cfg!(feature = "ui-styled"),
        },
        PillarInfo {
            feature: "data-grid",
            name: "Data Grid",
            crate_name: "adoreka-grid",
            enabled: cfg!(feature = "data-grid"),
            styled: cfg!(feature = "data-grid-styled"),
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
        assert_eq!(list[0].styled, cfg!(feature = "charts-styled"));
        assert_eq!(list[1].feature, "ui");
        assert_eq!(list[1].enabled, cfg!(feature = "ui"));
        assert_eq!(list[1].styled, cfg!(feature = "ui-styled"));
        assert_eq!(list[2].feature, "data-grid");
        assert_eq!(list[2].enabled, cfg!(feature = "data-grid"));
        assert_eq!(list[2].styled, cfg!(feature = "data-grid-styled"));
    }

    #[test]
    fn version_is_non_empty() {
        assert_ne!(VERSION, "");
    }
}
