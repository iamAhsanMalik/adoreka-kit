//! Pure-Rust unit tests for `primitives::collapsible`.

use super::context::{CollapsibleChangeReason, PanelHiddenMode, format_panel_size_vars};
use super::{css_vars, data_attrs};

#[test]
fn data_attr_and_css_var_constants_match_contract() {
    assert_eq!(data_attrs::OPEN, "data-open");
    assert_eq!(data_attrs::CLOSED, "data-closed");
    assert_eq!(data_attrs::PANEL_OPEN, "data-panel-open");
    assert_eq!(data_attrs::DISABLED, "data-disabled");
    assert_eq!(data_attrs::STARTING_STYLE, "data-starting-style");
    assert_eq!(data_attrs::ENDING_STYLE, "data-ending-style");
    assert_eq!(css_vars::PANEL_HEIGHT, "--collapsible-panel-height");
    assert_eq!(css_vars::PANEL_WIDTH, "--collapsible-panel-width");
    assert_eq!(CollapsibleChangeReason::TriggerPress.as_str(), "trigger-press");
    assert_eq!(CollapsibleChangeReason::None.as_str(), "none");
}

#[test]
fn hidden_mode_resolution_matrix() {
    assert_eq!(PanelHiddenMode::resolve(true, false, true, true), PanelHiddenMode::Visible);
    assert_eq!(PanelHiddenMode::resolve(false, true, false, true), PanelHiddenMode::Visible);
    assert_eq!(PanelHiddenMode::Visible.hidden_attr(), None);
    assert!(PanelHiddenMode::Visible.is_mounted());

    let until_found = PanelHiddenMode::resolve(false, false, true, true);
    assert_eq!(until_found, PanelHiddenMode::UntilFound);
    assert_eq!(until_found.hidden_attr(), Some("until-found"));
    assert!(until_found.is_mounted());

    let hidden = PanelHiddenMode::resolve(false, false, true, false);
    assert_eq!(hidden, PanelHiddenMode::Hidden);
    assert_eq!(hidden.hidden_attr(), Some(""));
    assert!(hidden.is_mounted());

    let unmounted = PanelHiddenMode::resolve(false, false, false, false);
    assert_eq!(unmounted, PanelHiddenMode::Unmounted);
    assert_eq!(unmounted.hidden_attr(), None);
    assert!(!unmounted.is_mounted());
}

#[test]
fn format_panel_size_vars_handles_all_combinations() {
    assert_eq!(format_panel_size_vars(None, None), None);
    assert_eq!(
        format_panel_size_vars(None, Some(120.0)).as_deref(),
        Some("--collapsible-panel-height: 120px;")
    );
    assert_eq!(
        format_panel_size_vars(Some(320.0), None).as_deref(),
        Some("--collapsible-panel-width: 320px;")
    );
    assert_eq!(
        format_panel_size_vars(Some(320.0), Some(120.0)).as_deref(),
        Some("--collapsible-panel-height: 120px; --collapsible-panel-width: 320px;")
    );
}
