//! Pure-Rust unit tests for `primitives::checkbox`.

use super::context::{
    CheckboxSnapshot, CheckboxState, HiddenInputPlan, data_attrs, resolve_hidden_input,
};

#[test]
fn tri_state_transitions_and_hidden_input_plan_work() {
    assert_eq!(CheckboxState::Unchecked.as_aria(), "false");
    assert_eq!(CheckboxState::Checked.as_aria(), "true");
    assert_eq!(CheckboxState::Indeterminate.as_aria(), "mixed");
    assert_eq!(CheckboxState::Indeterminate.toggle(), CheckboxState::Checked);
    assert_eq!(CheckboxState::Checked.toggle(), CheckboxState::Unchecked);

    let unchecked = CheckboxSnapshot {
        state: CheckboxState::Unchecked,
        disabled: false,
        read_only: false,
        required: false,
        parent: false,
    };
    assert_eq!(unchecked.next_state(), Some(CheckboxState::Checked));
    assert_eq!(CheckboxSnapshot { read_only: true, ..unchecked }.next_state(), None);
    assert_eq!(
        resolve_hidden_input(Some("terms"), Some("0"), unchecked),
        HiddenInputPlan::UncheckedFallback { name: "terms".to_owned(), value: "0".to_owned() },
    );
    assert_eq!(
        resolve_hidden_input(
            Some("terms"),
            Some("0"),
            CheckboxSnapshot { state: CheckboxState::Checked, ..unchecked },
        ),
        HiddenInputPlan::None,
    );
    assert_eq!(data_attrs::INDETERMINATE, "data-indeterminate");
}
