//! Pure-Rust unit tests for `primitives::switch`.

use dioxus::prelude::Key;
use keyboard_types::NamedKey;

use super::context::{
    SwitchChangeReason, SwitchState, data_attrs, is_toggle_key, resolve_form_value,
    should_render_unchecked_input,
};

#[test]
fn switch_state_and_form_helpers() {
    let off = SwitchState::default();
    assert_eq!(off.next_checked(), Some(true));
    assert_eq!(SwitchState { disabled: true, ..off }.next_checked(), None);
    assert_eq!(resolve_form_value(None), "on");
    assert!(should_render_unchecked_input(Some("notify"), Some("0"), off));
    assert!(!should_render_unchecked_input(
        Some("notify"),
        Some("0"),
        SwitchState { checked: true, ..off }
    ));
    assert!(is_toggle_key(&Key::Named(NamedKey::Enter)));
    assert!(is_toggle_key(&Key::Character(" ".into())));
    assert_eq!(data_attrs::CHECKED, "data-checked");
    assert_eq!(SwitchChangeReason::None.as_str(), "none");
}
