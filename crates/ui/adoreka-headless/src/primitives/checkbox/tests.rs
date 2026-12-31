//! Pure-Rust unit tests for `primitives::checkbox`.

use super::context::{
    CheckboxState, CheckboxVisualState, HiddenInputPlan, resolve_hidden_input,
};
use super::data_attrs;

#[test]
fn tri_state_aria_and_indicator_mounting() {
    let mixed = CheckboxState { checked: true, indeterminate: true, ..CheckboxState::default() };
    assert_eq!(mixed.visual_state(), CheckboxVisualState::Indeterminate);
    assert_eq!(mixed.aria_checked(), "mixed");
    assert!(mixed.should_mount_indicator(false));
    assert!(mixed.next_checked_on_toggle());

    let off = CheckboxState::default();
    assert!(!off.should_mount_indicator(false));
    assert!(off.should_mount_indicator(true));
    assert_eq!(data_attrs::INDETERMINATE, "data-indeterminate");
}

#[test]
fn hidden_input_plan_matrix() {
    let off = CheckboxState::default();
    assert_eq!(
        resolve_hidden_input(Some("agree"), Some("yes"), Some("no"), off),
        HiddenInputPlan::CheckboxAndUnchecked {
            name: "agree".into(),
            value: "yes".into(),
            unchecked_value: "no".into(),
        }
    );
    let on = CheckboxState { checked: true, ..off };
    assert_eq!(
        resolve_hidden_input(Some("agree"), None, Some("no"), on),
        HiddenInputPlan::CheckboxOnly { name: "agree".into(), value: "on".into() }
    );
}
