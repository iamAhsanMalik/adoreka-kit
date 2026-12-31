//! Pure-Rust unit tests for `primitives::tabs`.

use super::context::{
    ActivationDirection, TabEntry, compute_activation_direction, data_attrs,
    resolve_adjacent_enabled_index, resolve_edge_enabled_index,
};
use crate::core::Orientation;

fn sample_tabs() -> Vec<TabEntry> {
    vec![
        TabEntry { value: "a".to_owned(), index: 0, disabled: false },
        TabEntry { value: "b".to_owned(), index: 1, disabled: true },
        TabEntry { value: "c".to_owned(), index: 2, disabled: false },
    ]
}

#[test]
fn roving_navigation_skips_disabled_tabs_and_respects_looping() {
    let tabs = sample_tabs();
    assert_eq!(resolve_adjacent_enabled_index(&tabs, 0, 1, true), Some(2));
    assert_eq!(resolve_adjacent_enabled_index(&tabs, 2, 1, true), Some(0));
    assert_eq!(resolve_adjacent_enabled_index(&tabs, 2, 1, false), None);
    assert_eq!(resolve_edge_enabled_index(&tabs, false), Some(0));
    assert_eq!(resolve_edge_enabled_index(&tabs, true), Some(2));
}

#[test]
fn activation_direction_matches_orientation() {
    assert_eq!(
        compute_activation_direction(Orientation::Horizontal, Some(0), Some(2)),
        ActivationDirection::Right,
    );
    assert_eq!(
        compute_activation_direction(Orientation::Vertical, Some(2), Some(0)),
        ActivationDirection::Up,
    );
    assert_eq!(ActivationDirection::Down.as_str(), "down");
    assert_eq!(data_attrs::ACTIVE, "data-active");
}
