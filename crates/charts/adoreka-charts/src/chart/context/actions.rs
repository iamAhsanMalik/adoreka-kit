//! Brush/zoom, export, hover sync, and tooltip analytics actions for [`ChartContext`].

use std::rc::Rc;

use adoreka_charts_core::{
    ChartData, ChartKind, SceneConfig, TooltipAnalytics, compute_tooltip_analytics,
    resolve_brush_labels,
};
use dioxus::prelude::*;

use crate::chart::canvas2d::export_scene_rc_to_png_data_url;

use super::ChartContext;
use super::brush_math::{
    compute_pan_range, compute_zoom_range, compute_zoom_range_factor, raw_visible_len_categorical,
    raw_visible_len_numeric, raw_visible_len_series,
};
use super::types::{
    BrushAnchorState, ChartBrushEvent, ChartCallbacks, ChartHoverEvent, HoverBucketState,
    HoverState,
};

impl ChartContext {
    /// Returns the raw point/bucket count of the primary active dataset.
    #[must_use]
    pub fn raw_dataset_len(&self) -> usize {
        if *self.kind.peek() == ChartKind::Candlestick {
            return self.candles.peek().len();
        }
        let join = *self.join_by_label.peek();
        let hidden = self.hidden_series.peek();
        let num = self.numeric_series.peek();
        if !num.is_empty() {
            return raw_visible_len_numeric(&num, &hidden, join);
        }
        let cat = self.categorical_series.peek();
        if !cat.is_empty() {
            return raw_visible_len_categorical(&cat, &hidden, join);
        }
        let series = self.series.peek();
        raw_visible_len_series(&series, &hidden, join)
    }

    fn resolve_exact_brush_labels(&self, next: Option<(usize, usize)>) -> Option<(String, String)> {
        let cur_kind = *self.kind.peek();
        let cfg = SceneConfig::new(cur_kind)
            .with_x_scale(*self.x_scale.peek())
            .with_join_by_label(*self.join_by_label.peek())
            .with_join_duplicate_policy(*self.join_duplicate_policy.peek())
            .with_brush_range(next);
        let hidden = self.hidden_series.peek();
        if cur_kind == ChartKind::Candlestick {
            let c = self.candles.peek();
            return resolve_brush_labels(ChartData::Candles(&c), &hidden, &cfg);
        }
        let num = self.numeric_series.peek();
        if !num.is_empty() {
            return resolve_brush_labels(ChartData::NumericOwned(&num), &hidden, &cfg);
        }
        let cat = self.categorical_series.peek();
        if !cat.is_empty() {
            return resolve_brush_labels(ChartData::CategoricalOwned(&cat), &hidden, &cfg);
        }
        let s = self.series.peek();
        resolve_brush_labels(ChartData::Series(&s), &hidden, &cfg)
    }

    /// Sets an explicit inclusive raw-dataset brush window `(lo, hi)` and emits `on_brush`.
    pub fn set_brush_range_raw(&mut self, next: Option<(usize, usize)>) {
        let Some((lo, hi)) = next else {
            self.reset_zoom();
            return;
        };
        let total = self.raw_dataset_len();
        if total < 2 {
            return;
        }
        let max_idx = total - 1;
        let lo = lo.min(max_idx);
        let hi = hi.min(max_idx);
        let clamped = if lo <= hi { (lo, hi) } else { (hi, lo) };
        if clamped.0 == 0 && clamped.1 >= max_idx {
            self.reset_zoom();
            return;
        }
        if *self.brush_range.peek() == Some(clamped) {
            return;
        }
        let (start_label, end_label) = match self.resolve_exact_brush_labels(Some(clamped)) {
            Some((s, e)) => (Some(s), Some(e)),
            None => (None, None),
        };
        self.clear_selection();
        self.set_hover(None);
        self.brush_anchor.set(BrushAnchorState::PendingCapture);
        self.last_applied_brush.set(Some(clamped));
        self.brush_range.set(Some(clamped));
        ChartCallbacks::call(
            self.callbacks.brush,
            ChartBrushEvent { range: Some(clamped), start_label, end_label },
        );
    }

    /// Zooms the active brush window in or out around `anchor_ratio` (`0.0..=1.0`).
    pub fn zoom_brush_around(&mut self, anchor_ratio: f64, zoom_in: bool) {
        if !*self.brush_enabled.peek() {
            return;
        }
        let total = self.raw_dataset_len();
        if total < 4 {
            return;
        }
        let next = compute_zoom_range(*self.brush_range.peek(), total, anchor_ratio, zoom_in);
        self.set_brush_range_raw(next);
    }

    /// Zooms the active brush window around `anchor_ratio` using a continuous scale `factor`
    /// (`< 1.0` zooms in, `> 1.0` zooms out).
    pub(crate) fn zoom_brush_around_factor(&mut self, anchor_ratio: f64, factor: f64) {
        if !*self.brush_enabled.peek() {
            return;
        }
        let total = self.raw_dataset_len();
        if total < 4 {
            return;
        }
        let cur = *self.brush_range.peek();
        let next = compute_zoom_range_factor(cur, total, anchor_ratio, factor);
        if next != cur {
            self.set_brush_range_raw(next);
        }
    }

    /// Pans an active zoomed brush window horizontally by `delta_buckets`.
    pub fn pan_brush_by(&mut self, delta_buckets: isize) {
        if !*self.brush_enabled.peek() || delta_buckets == 0 {
            return;
        }
        let Some(cur) = *self.brush_range.peek() else {
            return;
        };
        let next = compute_pan_range(cur, self.raw_dataset_len(), delta_buckets);
        if next != cur {
            self.set_brush_range_raw(Some(next));
        }
    }

    /// Applies a brushed sub-window `(sub_lo, sub_hi)` relative to the currently visible buckets,
    /// mapping through `SceneIr::source_range_for` so zooming into LTTB/OHLC-downsampled charts
    /// slices the raw dataset for full-resolution detail.
    pub fn apply_brush_subrange(&mut self, sub_lo: usize, sub_hi: usize) {
        let (lo, hi) = if sub_lo <= sub_hi { (sub_lo, sub_hi) } else { (sub_hi, sub_lo) };
        if hi <= lo {
            return;
        }
        let sc = Rc::clone(&self.scene.peek());
        let (raw_lo, raw_hi) = sc.source_range_for(lo, hi);
        if raw_hi <= raw_lo {
            return;
        }
        let next = Some((raw_lo, raw_hi));

        let (start_label, end_label) = match self.resolve_exact_brush_labels(next) {
            Some((s, e)) => (Some(s), Some(e)),
            None => (
                sc.hit_buckets.get(lo).map(|b| b.label.clone()),
                sc.hit_buckets.get(hi).map(|b| b.label.clone()),
            ),
        };

        self.clear_selection();
        self.set_hover(None);
        // Mark PendingCapture so Root captures the exact sorted/joined raw endpoint anchor.
        self.brush_anchor.set(BrushAnchorState::PendingCapture);
        self.last_applied_brush.set(next);
        self.brush_range.set(next);
        ChartCallbacks::call(
            self.callbacks.brush,
            ChartBrushEvent { range: next, start_label, end_label },
        );
    }

    /// Resets any active brush/zoom window back to the full dataset.
    pub fn reset_zoom(&mut self) {
        if self.brush_range.peek().is_none() {
            return;
        }
        self.brush_range.set(None);
        self.last_applied_brush.set(None);
        self.brush_anchor.set(BrushAnchorState::Unset);
        self.brush_preview.set(None);
        self.clear_selection();
        ChartCallbacks::call(
            self.callbacks.brush,
            ChartBrushEvent { range: None, start_label: None, end_label: None },
        );
    }

    /// Exports the current compiled chart scene as a standalone XML SVG string.
    #[must_use]
    pub fn export_svg(&self) -> String {
        let sid = self.surface_id.read();
        adoreka_charts_core::to_svg_string_with_prefix(
            self.scene.read().as_ref(),
            &format!("dx-{sid}"),
        )
    }

    /// Exports the current compiled chart scene's data buckets as an RFC-4180 CSV string.
    #[must_use]
    pub fn export_csv(&self) -> String {
        self.scene.read().to_csv_string()
    }

    /// Renders the current compiled chart scene to an offscreen `HiDPI` HTML5 `Canvas2D` on `wasm32`
    /// styled from this chart's own `<figure>` element without cloning `SceneIr` (returns `None`
    /// on non-wasm targets).
    #[must_use]
    pub fn export_png(&self, scale: f64) -> Option<String> {
        let sc = Rc::clone(&self.scene.read());
        let id = format!("dx-chart-fig-{}", self.surface_id.read());
        export_scene_rc_to_png_data_url(&sc, scale, Some(&id))
    }

    /// Updates hover state while keeping `hover_bucket` isolated from 1px pointer moves inside
    /// the same bucket. Broadcasts bucket changes to `SyncGroup` and `on_hover`.
    pub fn set_hover(&mut self, next: Option<HoverState>) {
        self.set_hover_with_source(next, false);
    }

    /// Updates hover state, marking whether it originated from keyboard navigation (used for
    /// polite ARIA live announcements without flooding screen readers on mousemove).
    pub fn set_hover_with_source(&mut self, next: Option<HoverState>, is_keyboard: bool) {
        let next_bucket = next.map(|h| HoverBucketState {
            bucket_idx: h.bucket_idx,
            is_synced: h.is_synced,
            is_selected: h.is_selected,
            is_keyboard,
        });
        let next_ptr = next.map(|h| (h.client_x, h.client_y));
        let prev_bucket = *self.hover_bucket.peek();
        let bucket_changed = prev_bucket != next_bucket;

        if bucket_changed {
            if let Some(mut sync) = self.sync
                && *sync.enabled.peek()
            {
                let sc = self.scene.peek();
                if let Some(h) = next_bucket {
                    if let Some(bucket) = sc.hit_buckets.get(h.bucket_idx) {
                        let changed =
                            sync.active_label.peek().as_deref() != Some(bucket.label.as_str());
                        if changed {
                            sync.active_label.set(Some(bucket.label.clone()));
                        }
                    }
                } else {
                    let prev_lbl = prev_bucket
                        .and_then(|h| sc.hit_buckets.get(h.bucket_idx))
                        .map(|b| b.label.as_str());
                    if prev_lbl.is_some() && sync.active_label.peek().as_deref() == prev_lbl {
                        sync.active_label.set(None);
                    }
                }
            }
            self.hover_bucket.set(next_bucket);
            if self.callbacks.hover.try_peek().is_ok_and(|g| g.is_some()) {
                let evt = next_bucket.and_then(|h| {
                    self.scene.peek().hit_buckets.get(h.bucket_idx).map(|b| ChartHoverEvent {
                        bucket_idx: h.bucket_idx,
                        label: b.label.clone(),
                        is_keyboard: h.is_keyboard,
                    })
                });
                ChartCallbacks::call(self.callbacks.hover, evt);
            }
        }

        if *self.hover_pointer.peek() != next_ptr {
            self.hover_pointer.set(next_ptr);
        }
    }

    /// Returns active bucket identity without subscribing to high-frequency pointer coordinates.
    pub fn effective_hover_bucket(&self) -> Option<HoverBucketState> {
        if let Some(local) = *self.hover_bucket.read() {
            return Some(local);
        }
        if let Some(sel_idx) = *self.selected_bucket.read()
            && sel_idx < self.scene.read().hit_buckets.len()
        {
            return Some(HoverBucketState {
                bucket_idx: sel_idx,
                is_synced: false,
                is_selected: true,
                is_keyboard: false,
            });
        }
        let sync = self.sync?;
        if !*sync.enabled.read() {
            return None;
        }
        let active_label = sync.active_label.read();
        let label = active_label.as_deref()?;
        let scene = self.scene.read();
        let idx = scene.hit_buckets.iter().position(|b| b.label == label)?;
        Some(HoverBucketState {
            bucket_idx: idx,
            is_synced: true,
            is_selected: false,
            is_keyboard: false,
        })
    }

    /// Returns local hover state if active, otherwise falls back to pinned click selection,
    /// and finally resolves a matching bucket index from `SyncGroup`.
    pub fn effective_hover(&self) -> Option<HoverState> {
        let bucket_state = self.effective_hover_bucket()?;
        let scene = self.scene.read();
        let bucket = scene.hit_buckets.get(bucket_state.bucket_idx)?;
        let (client_x, client_y) = if !bucket_state.is_synced && !bucket_state.is_selected {
            (*self.hover_pointer.read()).unwrap_or_else(|| {
                (bucket.x.unwrap_or(scene.width * 0.5), bucket.y.unwrap_or(28.0))
            })
        } else {
            (bucket.x.unwrap_or(scene.width * 0.5), bucket.y.unwrap_or(28.0))
        };
        Some(HoverState {
            bucket_idx: bucket_state.bucket_idx,
            client_x,
            client_y,
            is_synced: bucket_state.is_synced,
            is_selected: bucket_state.is_selected,
        })
    }

    /// Computes live analytics (rank, % delta, % share, vs average) for the active hover bucket.
    pub fn tooltip_analytics(&self) -> Option<TooltipAnalytics> {
        let hover = self.effective_hover_bucket()?;
        let scene = self.scene.read();
        let bucket = scene.hit_buckets.get(hover.bucket_idx)?;
        Some(compute_tooltip_analytics(scene.as_ref(), bucket))
    }
}
