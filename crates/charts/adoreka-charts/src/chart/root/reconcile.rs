//! Selection & brush/zoom anchor reconciliation helpers for `chart::Root`.

use std::collections::BTreeSet;
use std::rc::Rc;

use adoreka_charts_core::{
    Candle, CategoricalSeries, ChartData, ChartKind, ChartSeries, JoinDuplicatePolicy,
    NumericSeries, SceneConfig, SceneIr, SceneWarning, XScaleKind, capture_brush_anchor,
    resolve_brush_anchor, resolve_brush_labels,
};
use dioxus::prelude::*;

use super::reconcile_math::{
    BrushAction, SelectionAction, clamp_brush_range, decide_brush_action, reconcile_selection_state,
};
use crate::chart::context::{
    BrushAnchorState, ChartBrushEvent, ChartCallbacks, ChartSelectEvent, HoverBucketState,
    raw_visible_len_categorical, raw_visible_len_numeric, raw_visible_len_series,
};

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
    pub(super) callbacks: ChartCallbacks,
}

impl ReconcileHandles {
    fn raw_len(&self, cur_kind: ChartKind, hidden: &BTreeSet<String>) -> usize {
        if cur_kind == ChartKind::Candlestick {
            return self.candles.peek().len();
        }
        let join = *self.join_by_label.peek();
        let num = self.numeric_series.peek();
        if !num.is_empty() {
            return raw_visible_len_numeric(&num, hidden, join);
        }
        let cat = self.categorical_series.peek();
        if !cat.is_empty() {
            return raw_visible_len_categorical(&cat, hidden, join);
        }
        raw_visible_len_series(&self.series.peek(), hidden, join)
    }

    fn with_chart_data(&self, cur_kind: ChartKind, f: &mut dyn FnMut(ChartData<'_>)) {
        if cur_kind == ChartKind::Candlestick {
            f(ChartData::Candles(&self.candles.peek()));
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
        f(ChartData::Series(&self.series.peek()));
    }

    fn emit_brush(&self, cur_kind: ChartKind, cfg: &SceneConfig, range: Option<(usize, usize)>) {
        let (start_label, end_label) = match range {
            Some(_) => {
                let mut labels = None;
                let hidden = self.hidden_sig.peek();
                self.with_chart_data(cur_kind, &mut |data| {
                    labels = resolve_brush_labels(data, &hidden, cfg);
                });
                labels.map_or((None, None), |(s, e)| (Some(s), Some(e)))
            }
            None => (None, None),
        };
        ChartCallbacks::call(
            self.callbacks.brush,
            ChartBrushEvent { range, start_label, end_label },
        );
    }

    fn clear_brush_and_emit(&mut self) {
        self.last_applied_brush.set(None);
        self.brush_anchor.set(BrushAnchorState::Unset);
        self.brush_sig.set(None);
        ChartCallbacks::call(
            self.callbacks.brush,
            ChartBrushEvent { range: None, start_label: None, end_label: None },
        );
    }

    fn reconcile_brush(
        &mut self,
        cur_kind: ChartKind,
        cur_brush: Option<(usize, usize)>,
        cfg: &SceneConfig,
    ) {
        let last_brush = *self.last_applied_brush.peek();
        let anchor_state = self.brush_anchor.peek().clone();
        match decide_brush_action(cur_brush, last_brush, &anchor_state) {
            BrushAction::ClearAnchor => {
                self.last_applied_brush.set(None);
                self.brush_anchor.set(BrushAnchorState::Unset);
            }
            BrushAction::Capture => {
                let Some(raw) = cur_brush else {
                    self.clear_brush_and_emit();
                    return;
                };
                let (mut valid, mut cap) = (None, None);
                {
                    let hidden = self.hidden_sig.peek();
                    let clamped = clamp_brush_range(raw, self.raw_len(cur_kind, &hidden));
                    let eff_cfg = cfg.clone().with_brush_range(clamped);
                    if clamped.is_some() {
                        self.with_chart_data(cur_kind, &mut |data| {
                            valid = resolve_brush_anchor(data, &hidden, &eff_cfg, None);
                            if valid.is_some() {
                                cap = capture_brush_anchor(data, &hidden, &eff_cfg);
                            }
                        });
                    }
                }
                let Some(next) = valid else {
                    self.clear_brush_and_emit();
                    return;
                };
                self.last_applied_brush.set(Some(next));
                self.brush_anchor.set(BrushAnchorState::Captured(cap));
                if Some(next) != cur_brush {
                    self.brush_sig.set(Some(next));
                    let eff_cfg = cfg.clone().with_brush_range(Some(next));
                    self.emit_brush(cur_kind, &eff_cfg, Some(next));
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
                        resolved = resolve_brush_anchor(data, &hidden, cfg, anchor_opt);
                    });
                }
                if resolved != cur_brush {
                    self.last_applied_brush.set(resolved);
                    self.brush_sig.set(resolved);
                    if resolved.is_none() {
                        self.brush_anchor.set(BrushAnchorState::Unset);
                    }
                    let eff_cfg = cfg.clone().with_brush_range(resolved);
                    self.emit_brush(cur_kind, &eff_cfg, resolved);
                }
            }
            BrushAction::NoOp => {}
        }
    }

    pub(super) fn run_step(&mut self) {
        let cur_kind = *self.kind.read();
        let cur_brush = *self.brush_sig.read();
        let cur_sel = *self.selected_sig.read();
        let sc = Rc::clone(&self.scene.read());

        if *self.prev_warnings.peek() != sc.warnings {
            self.prev_warnings.set(sc.warnings.clone());
            ChartCallbacks::call(self.callbacks.warnings, sc.warnings.clone());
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
                ChartCallbacks::call(
                    self.callbacks.select,
                    ChartSelectEvent { bucket_idx: None, label: None },
                );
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
        self.reconcile_brush(cur_kind, cur_brush, &cfg);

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
            if emit_clear {
                ChartCallbacks::call(
                    self.callbacks.select,
                    ChartSelectEvent { bucket_idx: None, label: None },
                );
            }
        }
    }
}
