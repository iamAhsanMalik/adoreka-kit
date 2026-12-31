//! Pure-Rust unit tests for `primitives::collapsible`.

use super::context::{CollapsibleState, css_vars, data_attrs, panel_css_vars};
use crate::core::render::TransitionStatus;

#[test]
fn state_and_css_vars_reflect_open_and_closed_modes() {
    let open = CollapsibleState {
        open: true,
        disabled: false,
        transition_status: TransitionStatus::Idle,
    };
    let closed = CollapsibleState { open: false, ..open };

    assert_eq!(open.data_state(), "open");
    assert_eq!(closed.data_state(), "closed");
    assert_eq!(
        panel_css_vars(true, Some(120.0), None),
        format!("{}: 120px; {}: auto;", css_vars::PANEL_HEIGHT, css_vars::PANEL_WIDTH),
    );
    assert_eq!(
        panel_css_vars(false, Some(120.0), Some(320.0)),
        format!("{}: 0px; {}: 0px;", css_vars::PANEL_HEIGHT, css_vars::PANEL_WIDTH),
    );
    assert_eq!(data_attrs::PANEL_OPEN, "data-panel-open");
}
