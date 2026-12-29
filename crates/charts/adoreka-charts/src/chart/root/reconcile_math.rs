//! Pure decision and range-clamping helpers for `chart::root::reconcile`.

use adoreka_charts_core::HitBucket;

use crate::chart::context::BrushAnchorState;

/// Pure decision helper distinguishing external controlled writes to `selected_bucket` from
/// live-data updates so caller-driven selections never snap back to old labels.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SelectionAction {
    NoOp,
    Update {
        next_sel: Option<usize>,
        update_sel: bool,
        next_last: Option<usize>,
        next_label: Option<String>,
        emit_clear: bool,
    },
}

pub(super) fn reconcile_selection_state(
    buckets: &[HitBucket],
    cur_sel: Option<usize>,
    last_applied: Option<usize>,
    cur_label: Option<&str>,
) -> SelectionAction {
    if cur_sel != last_applied {
        return match cur_sel {
            Some(sel) => {
                if let Some(b) = buckets.get(sel) {
                    SelectionAction::Update {
                        next_sel: None,
                        update_sel: false,
                        next_last: Some(sel),
                        next_label: Some(b.label.clone()),
                        emit_clear: false,
                    }
                } else {
                    SelectionAction::Update {
                        next_sel: None,
                        update_sel: true,
                        next_last: None,
                        next_label: None,
                        emit_clear: true,
                    }
                }
            }
            None => SelectionAction::Update {
                next_sel: None,
                update_sel: false,
                next_last: None,
                next_label: None,
                emit_clear: false,
            },
        };
    }

    let Some(sel) = cur_sel else {
        return SelectionAction::NoOp;
    };
    if let Some(lbl) = cur_label {
        if buckets.get(sel).is_some_and(|b| b.label == lbl) {
            SelectionAction::NoOp
        } else if let Some(new_idx) = buckets.iter().position(|b| b.label == lbl) {
            SelectionAction::Update {
                next_sel: Some(new_idx),
                update_sel: true,
                next_last: Some(new_idx),
                next_label: Some(lbl.to_string()),
                emit_clear: false,
            }
        } else {
            SelectionAction::Update {
                next_sel: None,
                update_sel: true,
                next_last: None,
                next_label: None,
                emit_clear: true,
            }
        }
    } else if let Some(bucket) = buckets.get(sel) {
        SelectionAction::Update {
            next_sel: None,
            update_sel: false,
            next_last: Some(sel),
            next_label: Some(bucket.label.clone()),
            emit_clear: false,
        }
    } else {
        SelectionAction::Update {
            next_sel: None,
            update_sel: true,
            next_last: None,
            next_label: None,
            emit_clear: true,
        }
    }
}

/// Pure decision helper classifying a brush update as external (capture new anchor),
/// freshly dragged (`brush_anchor` is `PendingCapture`), or live-data shift.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum BrushAction {
    NoOp,
    Capture,
    ClearAnchor,
}

pub(super) fn decide_brush_action(
    cur_brush: Option<(usize, usize)>,
    last_applied: Option<(usize, usize)>,
    anchor_state: &BrushAnchorState,
) -> BrushAction {
    if cur_brush != last_applied {
        return if cur_brush.is_some() { BrushAction::Capture } else { BrushAction::ClearAnchor };
    }
    if cur_brush.is_some() && !matches!(anchor_state, BrushAnchorState::Captured(_)) {
        BrushAction::Capture
    } else {
        BrushAction::NoOp
    }
}

/// Normalizes and clamps a controlled `(lo, hi)` brush range into `0..=total-1`.
/// Returns `None` when fewer than 2 points exist, the clamped span collapses to a single
/// point, or the window covers the full dataset.
pub(super) fn clamp_brush_range(raw: (usize, usize), total: usize) -> Option<(usize, usize)> {
    if total < 2 {
        return None;
    }
    let max_idx = total - 1;
    let (a, b) = (raw.0.min(max_idx), raw.1.min(max_idx));
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    (hi > lo && !(lo == 0 && hi >= max_idx)).then_some((lo, hi))
}
