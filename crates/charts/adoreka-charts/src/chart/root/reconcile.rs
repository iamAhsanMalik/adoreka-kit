//! Selection & brush/zoom anchor reconciliation helpers for `chart::Root`.

use std::collections::BTreeSet;
use std::rc::Rc;

use adoreka_charts_core::{
    Candle, CategoricalSeries, ChartData, ChartKind, ChartSeries, HitBucket, JoinDuplicatePolicy,
    NumericSeries, SceneConfig, SceneIr, SceneWarning, XScaleKind, capture_brush_anchor,
    resolve_brush_anchor,
};
use dioxus::prelude::*;

use crate::chart::context::{
    BrushAnchorState, ChartBrushEvent, ChartSelectEvent, HoverBucketState,
};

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
/// freshly dragged (`brush_anchor` is `None`), or live-data shift (re-resolve existing anchor).
#[derive(Debug, PartialEq)]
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

#[derive(Clone, Copy)]
pub(super) struct ReconcileHandles {
    pub(super) kind: ReadSignal<ChartKind>,
    pub(super) x_scale: ReadSignal<XScaleKind>,
    pub(super) join_by_label: ReadSignal<bool>,
    pub(super) join_duplicate_policy: ReadSignal<JoinDuplicatePolicy>,
    pub(super) series: ReadSignal<Vec<ChartSeries>>,
    pub(super) numeric_series: ReadSignal<Vec<NumericSeries>>,
    pub(super) categorical_series: ReadSignal<Vec<CategoricalSeries>>,
    pub(super) candles: ReadSignal<Vec<Candle>>,
    pub(super) hidden_sig: Signal<BTreeSet<String>>,
    pub(super) scene: Memo<Rc<SceneIr>>,
    pub(super) prev_kind: Signal<ChartKind>,
    pub(super) prev_warnings: Signal<Vec<SceneWarning>>,
    pub(super) hover_bucket: Signal<Option<HoverBucketState>>,
    pub(super) hover_pointer: Signal<Option<(f64, f64)>>,
    pub(super) selected_sig: Signal<Option<usize>>,
    pub(super) selected_label: Signal<Option<String>>,
    pub(super) last_applied_selected: Signal<Option<usize>>,
    pub(super) brush_sig: Signal<Option<(usize, usize)>>,
    pub(super) brush_anchor: Signal<BrushAnchorState>,
    pub(super) last_applied_brush: Signal<Option<(usize, usize)>>,
    pub(super) brush_preview: Signal<Option<(f64, f64)>>,
    pub(super) on_warnings: Option<EventHandler<Vec<SceneWarning>>>,
    pub(super) on_brush: Option<EventHandler<ChartBrushEvent>>,
    pub(super) on_select: Option<EventHandler<ChartSelectEvent>>,
}

impl ReconcileHandles {
    fn with_chart_data(&self, cur_kind: ChartKind, f: &mut dyn FnMut(ChartData<'_>)) {
        if cur_kind == ChartKind::Candlestick {
            let c = self.candles.peek();
            f(ChartData::Candles(&c));
            return;
        }
        let num = self.numeric_series.peek();
        if !num.is_empty() {
            f(ChartData::NumericOwned(&num));
            return;
        }
        let cat = self.categorical_series.peek();
        if !cat.is_empty() {
            f(ChartData::CategoricalOwned(&cat));
            return;
        }
        let s = self.series.peek();
        f(ChartData::Series(&s));
    }

    fn clear_brush_and_emit(&mut self) {
        self.last_applied_brush.set(None);
        self.brush_anchor.set(BrushAnchorState::Unset);
        self.brush_sig.set(None);
        if let Some(cb) = self.on_brush {
            cb.call(ChartBrushEvent { range: None, start_label: None, end_label: None });
        }
    }

    pub(super) fn run_step(&mut self) {
        let cur_kind = *self.kind.read();
        let cur_brush = *self.brush_sig.read();
        let cur_sel = *self.selected_sig.read();
        let sc = Rc::clone(&self.scene.read());

        if let Some(cb) = self.on_warnings
            && *self.prev_warnings.peek() != sc.warnings
        {
            self.prev_warnings.set(sc.warnings.clone());
            cb.call(sc.warnings.clone());
        }

        if *self.prev_kind.peek() != cur_kind {
            self.prev_kind.set(cur_kind);
            self.hover_bucket.set(None);
            self.hover_pointer.set(None);
            self.brush_preview.set(None);
            if cur_brush.is_some() {
                self.clear_brush_and_emit();
            }
            if cur_sel.is_some() {
                self.last_applied_selected.set(None);
                self.selected_label.set(None);
                self.selected_sig.set(None);
                if let Some(cb) = self.on_select {
                    cb.call(ChartSelectEvent { bucket_idx: None, label: None });
                }
            }
            return;
        }

        let cur_hb = *self.hover_bucket.peek();
        if let Some(hb) = cur_hb
            && hb.bucket_idx >= sc.hit_buckets.len()
        {
            self.hover_bucket.set(None);
            self.hover_pointer.set(None);
        }

        let cfg = SceneConfig::new(cur_kind)
            .with_x_scale(*self.x_scale.peek())
            .with_join_by_label(*self.join_by_label.peek())
            .with_join_duplicate_policy(*self.join_duplicate_policy.peek())
            .with_brush_range(cur_brush);

        let last_brush = *self.last_applied_brush.peek();
        let anchor_state = self.brush_anchor.peek().clone();
        match decide_brush_action(cur_brush, last_brush, &anchor_state) {
            BrushAction::ClearAnchor => {
                self.last_applied_brush.set(None);
                self.brush_anchor.set(BrushAnchorState::Unset);
            }
            BrushAction::Capture => {
                let (mut valid, mut cap) = (None, None);
                {
                    let hidden = self.hidden_sig.peek();
                    self.with_chart_data(cur_kind, &mut |data| {
                        valid = resolve_brush_anchor(data, &hidden, &cfg, None);
                        if valid.is_some() {
                            cap = capture_brush_anchor(data, &hidden, &cfg);
                        }
                    });
                }
                if valid.is_none() {
                    self.clear_brush_and_emit();
                } else {
                    self.last_applied_brush.set(cur_brush);
                    self.brush_anchor.set(BrushAnchorState::Captured(cap));
                }
            }
            BrushAction::NoOp if cur_brush.is_some() => {
                let anchor_opt = match &anchor_state {
                    BrushAnchorState::Captured(a) => a.as_ref(),
                    _ => None,
                };
                let mut resolved = None;
                {
                    let hidden = self.hidden_sig.peek();
                    self.with_chart_data(cur_kind, &mut |data| {
                        resolved = resolve_brush_anchor(data, &hidden, &cfg, anchor_opt);
                    });
                }
                if resolved != cur_brush {
                    self.last_applied_brush.set(resolved);
                    self.brush_sig.set(resolved);
                    if resolved.is_none() {
                        self.brush_anchor.set(BrushAnchorState::Unset);
                        if let Some(cb) = self.on_brush {
                            cb.call(ChartBrushEvent {
                                range: None,
                                start_label: None,
                                end_label: None,
                            });
                        }
                    }
                }
            }
            BrushAction::NoOp => {}
        }

        let last_sel = *self.last_applied_selected.peek();
        let cur_sel_lbl = self.selected_label.peek().clone();
        if let SelectionAction::Update { next_sel, update_sel, next_last, next_label, emit_clear } =
            reconcile_selection_state(&sc.hit_buckets, cur_sel, last_sel, cur_sel_lbl.as_deref())
        {
            self.last_applied_selected.set(next_last);
            self.selected_label.set(next_label);
            if update_sel {
                self.selected_sig.set(next_sel);
            }
            if emit_clear && let Some(cb) = self.on_select {
                cb.call(ChartSelectEvent { bucket_idx: None, label: None });
            }
        }
    }
}
