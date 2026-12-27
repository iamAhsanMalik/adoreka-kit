//! Integration test ensuring `adoreka_kit::prelude::*` compiles cleanly without collisions.

#![forbid(unsafe_code)]

use adoreka_kit::prelude::*;

#[test]
fn umbrella_prelude_exports_metadata() {
    assert_ne!(VERSION, "");
    assert_eq!(pillars().len(), 3);
}

#[cfg(feature = "ui")]
#[test]
fn umbrella_prelude_includes_ui_headless() {
    assert_eq!(aria_bool(true), "true");
    assert_eq!(data_flag(true), Some(""));
    assert_eq!(roving_next_index(0, 3, 1, true), 1);
}

#[cfg(feature = "ui-styled")]
#[test]
fn umbrella_prelude_includes_ui_styled_and_css() {
    assert_ne!(TOKENS_CSS, "");
    assert_ne!(CORE_CSS, "");
    assert_ne!(DATA_CSS, "");
    assert_ne!(NAVIGATION_CSS, "");
    assert_ne!(ENTERPRISE_CSS, "");
    assert_eq!(adoreka_kit::styled::DATA_CSS, DATA_CSS);
    assert_eq!(adoreka_kit::styled::NAVIGATION_CSS, NAVIGATION_CSS);
    let _variant = ButtonVariant::default();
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
