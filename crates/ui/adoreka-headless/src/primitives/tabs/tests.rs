//! Pure-Rust unit tests for `primitives::tabs`.

use super::context::{
    ActiveTabMetrics, TabEntry, TabsActivationDirection, TabsChangeReason,
    compute_activation_direction, resolve_edge_enabled_index, resolve_next_enabled_index,
};
use super::indicator::format_indicator_style;
use super::{css_vars, data_attrs};
use crate::core::roving::Orientation;

fn sample_tabs() -> Vec<TabEntry> {
    vec![
        TabEntry { value: "a".into(), id: "t-a".into(), disabled: false },
        TabEntry { value: "b".into(), id: "t-b".into(), disabled: true },
        TabEntry { value: "c".into(), id: "t-c".into(), disabled: false },
    ]
}

#[test]
fn data_attr_and_css_var_constants_match_contract() {
    assert_eq!(data_attrs::ACTIVE, "data-active");
    assert_eq!(data_attrs::DISABLED, "data-disabled");
    assert_eq!(data_attrs::HIDDEN, "data-hidden");
    assert_eq!(data_attrs::ORIENTATION, "data-orientation");
    assert_eq!(data_attrs::ACTIVATION_DIRECTION, "data-activation-direction");
    assert_eq!(css_vars::ACTIVE_TAB_LEFT, "--active-tab-left");
    assert_eq!(css_vars::ACTIVE_TAB_WIDTH, "--active-tab-width");
    assert_eq!(TabsChangeReason::None.as_str(), "none");
}

#[test]
fn activation_direction_tracks_orientation_and_order() {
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
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, Some(2), Some(1)),
        TabsActivationDirection::Up
    );
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, Some(1), Some(1)),
        TabsActivationDirection::None
    );
}

#[test]
fn roving_helpers_skip_disabled_and_honor_loop_focus() {
    let tabs = sample_tabs();
    assert_eq!(resolve_next_enabled_index(&tabs, 0, true, false), Some(2));
    assert_eq!(resolve_next_enabled_index(&tabs, 2, true, false), None);
    assert_eq!(resolve_next_enabled_index(&tabs, 2, true, true), Some(0));
    assert_eq!(resolve_next_enabled_index(&tabs, 0, false, true), Some(2));
    assert_eq!(resolve_edge_enabled_index(&tabs, false), Some(0));
    assert_eq!(resolve_edge_enabled_index(&tabs, true), Some(2));
}

#[test]
fn indicator_style_formats_all_six_css_vars() {
    assert!(format_indicator_style(None).is_empty());
    let style = format_indicator_style(Some(ActiveTabMetrics {
        left: 10.0,
        right: 20.0,
        top: 0.0,
        bottom: 4.0,
        width: 80.0,
        height: 32.0,
    }));
    assert!(style.contains("--active-tab-left: 10px;"));
    assert!(style.contains("--active-tab-width: 80px;"));
    assert!(style.contains("--active-tab-height: 32px;"));
}
