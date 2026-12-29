//! Unit tests for `chart::root::reconcile`.

use adoreka_charts_core::HitBucket;

use super::reconcile_math::{
    BrushAction, SelectionAction, clamp_brush_range, decide_brush_action, reconcile_selection_state,
};
use crate::chart::context::BrushAnchorState;

fn make_buckets(labels: &[&str]) -> Vec<HitBucket> {
    labels
        .iter()
        .enumerate()
        .map(|(index, lbl)| HitBucket {
            index,
            label: (*lbl).to_string(),
            x: None,
            y: None,
            in_r: None,
            out_r: None,
            start_deg: None,
            end_deg: None,
            primary_value: None,
            rows: Vec::new(),
        })
        .collect()
}

#[test]
fn external_brush_and_selection_writes_override_old_anchors() {
    assert_eq!(
        decide_brush_action(Some((4, 8)), Some((1, 3)), &BrushAnchorState::Captured(None)),
        BrushAction::Capture
    );
    assert_eq!(
        decide_brush_action(None, Some((1, 3)), &BrushAnchorState::Captured(None)),
        BrushAction::ClearAnchor
    );
    assert_eq!(
        decide_brush_action(Some((2, 5)), Some((2, 5)), &BrushAnchorState::PendingCapture),
        BrushAction::Capture
    );
    assert_eq!(
        decide_brush_action(Some((2, 5)), Some((2, 5)), &BrushAnchorState::Captured(None)),
        BrushAction::NoOp
    );

    let buckets = make_buckets(&["B", "C", "D"]);
    assert_eq!(
        reconcile_selection_state(&buckets, Some(0), Some(2), Some("D")),
        SelectionAction::Update {
            next_sel: None,
            update_sel: false,
            next_last: Some(0),
            next_label: Some("B".to_string()),
            emit_clear: false,
        }
    );
}

#[test]
fn reconcile_selection_reanchors_by_label_and_clears_when_evicted() {
    let buckets = make_buckets(&["B", "C", "D"]);
    assert_eq!(
        reconcile_selection_state(&buckets, Some(2), Some(2), Some("C")),
        SelectionAction::Update {
            next_sel: Some(1),
            update_sel: true,
            next_last: Some(1),
            next_label: Some("C".to_string()),
            emit_clear: false,
        }
    );
    assert_eq!(
        reconcile_selection_state(&buckets, Some(0), Some(0), Some("A")),
        SelectionAction::Update {
            next_sel: None,
            update_sel: true,
            next_last: None,
            next_label: None,
            emit_clear: true,
        }
    );
    assert_eq!(
        reconcile_selection_state(&buckets, Some(1), Some(1), Some("C")),
        SelectionAction::NoOp
    );
}

#[test]
fn clamp_brush_range_normalizes_and_bounds_controlled_ranges() {
    assert_eq!(clamp_brush_range((5, 999), 10), Some((5, 9)));
    assert_eq!(clamp_brush_range((8, 2), 10), Some((2, 8)));
    assert_eq!(clamp_brush_range((15, 20), 10), None);
    assert_eq!(clamp_brush_range((0, 999), 10), None);
    assert_eq!(clamp_brush_range((0, 1), 1), None);
    assert_eq!(clamp_brush_range((3, 3), 10), None);
}
