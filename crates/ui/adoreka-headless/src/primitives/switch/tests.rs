//! Pure-Rust unit tests for `primitives::switch`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};

use super::context::{
    SwitchState, data_attrs, is_toggle_key, resolve_form_value, should_render_unchecked_input,
};

#[test]
fn switch_state_and_form_helpers_behave_predictably() {
    let off = SwitchState { checked: false, disabled: false, read_only: false, required: false };
    assert_eq!(off.data_state(), "unchecked");
    assert_eq!(off.next_checked(), Some(true));
    assert_eq!(off.tab_index_str(), "0");
    assert_eq!(SwitchState { disabled: true, ..off }.next_checked(), None);
    assert_eq!(SwitchState { read_only: true, ..off }.next_checked(), None);
    assert_eq!(resolve_form_value(None), "on");
    assert!(should_render_unchecked_input(Some("notify"), Some("0"), off));
    assert!(!should_render_unchecked_input(
        Some("notify"),
        Some("0"),
        SwitchState { checked: true, ..off },
    ));
    assert!(is_toggle_key(&Key::Named(NamedKey::Enter)));
    assert!(is_toggle_key(&Key::Character(" ".into())));
    assert_eq!(data_attrs::CHECKED, "data-checked");
}
