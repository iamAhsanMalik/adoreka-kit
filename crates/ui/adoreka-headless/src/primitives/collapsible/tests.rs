//! Pure-Rust unit tests for `primitives::collapsible`.

use super::context::{CollapsibleChangeReason, PanelHiddenMode, format_panel_size_vars};
use super::{css_vars, data_attrs};

#[test]
fn hidden_mode_precedence() {
    assert_eq!(PanelHiddenMode::resolve(true, false, false, false), PanelHiddenMode::Visible);
    assert_eq!(PanelHiddenMode::resolve(false, false, true, true), PanelHiddenMode::UntilFound);
    assert_eq!(PanelHiddenMode::UntilFound.hidden_attr(), Some("until-found"));
    assert_eq!(PanelHiddenMode::resolve(false, false, true, false), PanelHiddenMode::Hidden);
    assert_eq!(PanelHiddenMode::resolve(false, false, false, false), PanelHiddenMode::Unmounted);
}

#[test]
fn css_vars_and_constants_match_base_ui() {
    assert_eq!(data_attrs::PANEL_OPEN, "data-panel-open");
    assert_eq!(css_vars::PANEL_HEIGHT, "--collapsible-panel-height");
    assert_eq!(CollapsibleChangeReason::TriggerPress.as_str(), "trigger-press");
    assert_eq!(
        format_panel_size_vars(true, Some(300.0), Some(120.0)),
        "--collapsible-panel-height: 120px; --collapsible-panel-width: 300px;"
    );
}
