//! Pure-Rust unit tests for `primitives::checkbox`.

use super::context::{CheckboxState, CheckboxVisualState, HiddenInputPlan, resolve_hidden_input};
use super::data_attrs;

fn make_state(checked: bool, indeterminate: bool) -> CheckboxState {
    CheckboxState { checked, indeterminate, ..CheckboxState::default() }
}

#[test]
fn visual_state_aria_and_toggle_matrix() {
    let unchecked = make_state(false, false);
    assert_eq!(unchecked.visual_state(), CheckboxVisualState::Unchecked);
    assert_eq!(unchecked.aria_checked(), "false");
    assert!(unchecked.is_data_unchecked());
    assert!(!unchecked.should_mount_indicator(false));
    assert!(unchecked.should_mount_indicator(true));
    assert!(unchecked.next_checked_on_toggle());

    let checked = make_state(true, false);
    assert_eq!(checked.visual_state(), CheckboxVisualState::Checked);
    assert_eq!(checked.aria_checked(), "true");
    assert!(checked.is_data_checked());
    assert!(checked.should_mount_indicator(false));
    assert!(!checked.next_checked_on_toggle());

    let mixed = make_state(false, true);
    assert_eq!(mixed.visual_state(), CheckboxVisualState::Indeterminate);
    assert_eq!(mixed.aria_checked(), "mixed");
    assert!(!mixed.is_data_checked());
    assert!(!mixed.is_data_unchecked());
    assert!(mixed.next_checked_on_toggle());
    assert_eq!(data_attrs::INDETERMINATE, "data-indeterminate");
}

#[test]
fn hidden_input_plan_handles_unchecked_value() {
    let unchecked = make_state(false, false);
    assert_eq!(
        resolve_hidden_input(None, Some("yes"), Some("no"), unchecked),
        HiddenInputPlan::None
    );
    assert_eq!(
        resolve_hidden_input(Some("terms"), Some("accepted"), Some("declined"), unchecked),
        HiddenInputPlan::CheckboxAndUnchecked {
            name: "terms".into(),
            value: "accepted".into(),
            unchecked_value: "declined".into(),
        }
    );
}
