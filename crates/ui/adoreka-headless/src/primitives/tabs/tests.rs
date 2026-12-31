//! Pure-Rust unit tests for `primitives::tabs`.

use crate::core::Orientation;

use super::context::{
    ActiveTabMetrics, TabEntry, TabsActivationDirection, compute_activation_direction,
    resolve_edge_enabled_index, resolve_next_enabled_index,
};
use super::indicator::format_indicator_style;
use super::{css_vars, data_attrs};

#[test]
fn activation_direction_tracks_orientation() {
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, Some(0), Some(2)),
        TabsActivationDirection::Right
    );
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, Some(2), Some(0)),
        TabsActivationDirection::Left
    );
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, Some(0), Some(1)),
        TabsActivationDirection::Down
    );
}

#[test]
fn roving_skips_disabled_and_respects_loop() {
    let tabs = vec![
        TabEntry { value: "a".into(), id: "t-a".into(), disabled: false },
        TabEntry { value: "b".into(), id: "t-b".into(), disabled: true },
        TabEntry { value: "c".into(), id: "t-c".into(), disabled: false },
    ];
    assert_eq!(resolve_next_enabled_index(&tabs, 0, true, false), Some(2));
    assert_eq!(resolve_next_enabled_index(&tabs, 2, true, false), None);
    assert_eq!(resolve_next_enabled_index(&tabs, 2, true, true), Some(0));
    assert_eq!(resolve_edge_enabled_index(&tabs, true), Some(2));
}

#[test]
fn indicator_style_and_constants() {
    assert_eq!(data_attrs::ACTIVE, "data-active");
    assert_eq!(css_vars::ACTIVE_TAB_LEFT, "--active-tab-left");
    let style = format_indicator_style(Some(ActiveTabMetrics {
        left: 10.0,
        right: 20.0,
        top: 0.0,
        bottom: 0.0,
        width: 80.0,
        height: 36.0,
    }));
    assert!(style.contains("--active-tab-width: 80px;"));
}
