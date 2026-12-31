//! Pure-Rust unit tests for `primitives::accordion`.

use crate::core::events::ChangeEventDetails;

use super::context::{
    AccordionChangeReason, PanelVisibility, compute_next_value, panel_css_vars,
    resolve_panel_visibility,
};
use super::{css_vars, data_attrs};

#[test]
fn single_mode_and_collapsible_rules() {
    let open = vec!["a".to_owned()];
    assert_eq!(compute_next_value(&open, "b", false, true, false), Some(vec!["b".to_owned()]));
    assert_eq!(compute_next_value(&open, "a", false, true, false), Some(vec![]));
    assert_eq!(compute_next_value(&open, "a", false, false, false), None);
}

#[test]
fn multiple_mode_and_disabled_rules() {
    let open = vec!["a".to_owned()];
    assert_eq!(
        compute_next_value(&open, "b", true, false, false),
        Some(vec!["a".to_owned(), "b".to_owned()])
    );
    assert_eq!(compute_next_value(&open, "b", true, true, true), None);
}

#[test]
fn visibility_precedence_matches_base_ui() {
    assert_eq!(
        resolve_panel_visibility(false, false, true, true),
        PanelVisibility { should_render: true, hidden_attr: Some("until-found") }
    );
    assert_eq!(
        resolve_panel_visibility(false, false, true, false),
        PanelVisibility { should_render: true, hidden_attr: Some("") }
    );
    assert_eq!(
        resolve_panel_visibility(false, false, false, false),
        PanelVisibility { should_render: false, hidden_attr: None }
    );
}

#[test]
fn constants_and_cancelable_details() {
    assert_eq!(data_attrs::PANEL_OPEN, "data-panel-open");
    assert_eq!(css_vars::PANEL_HEIGHT, "--accordion-panel-height");
    assert!(panel_css_vars(true).contains("auto"));
    assert!(panel_css_vars(false).contains("0px"));

    let details = ChangeEventDetails::new(AccordionChangeReason::TriggerPress);
    let copy = details.clone();
    copy.cancel();
    assert!(details.is_canceled());
    assert_eq!(details.reason.as_str(), "trigger-press");
}
