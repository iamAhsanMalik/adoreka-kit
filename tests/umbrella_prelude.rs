//! Integration test ensuring `adoreka_kit::prelude::*` compiles cleanly without collisions.

#![forbid(unsafe_code)]

use adoreka_kit::prelude::*;

#[test]
fn umbrella_prelude_exports_metadata() {
    assert_ne!(VERSION, "");
    assert_eq!(pillars().len(), 3);
}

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
#[test]
fn umbrella_prelude_includes_ui_headless() {
    assert_eq!(aria_bool(true), "true");
    assert_eq!(data_flag(true), Some(""));
    assert_eq!(roving_next_index(0, 3, 1, true), 1);
}

#[cfg(all(feature = "ui-core", feature = "ui-forms", feature = "ui-enterprise"))]
#[test]
fn umbrella_prelude_includes_promoted_base_and_studio_types() {
    assert_eq!(ButtonVariant::Primary.as_str(), "primary");
    assert_eq!(BadgeVariant::Success.as_str(), "success");
    assert_eq!(CardVariant::Elevated.as_str(), "elevated");
    assert_eq!(InputSize::Sm.as_str(), "sm");
    let opt = StudioOption::new("editorial", "Editorial");
    assert_eq!(opt.id, "editorial");
}

#[cfg(feature = "data-grid")]
#[test]
fn umbrella_prelude_includes_data_grid() {
    assert_eq!(Combine::All, Combine::All);
}

#[cfg(any(
    feature = "charts",
    feature = "charts-cartesian",
    feature = "charts-polar",
    feature = "charts-candlestick",
    feature = "charts-canvas",
    feature = "charts-world-map",
    feature = "charts-serde",
))]
#[test]
fn umbrella_prelude_includes_charts() {
    let pt = DataPoint::new("Q1", 42.0);
    assert_eq!(pt.label, "Q1");
}
