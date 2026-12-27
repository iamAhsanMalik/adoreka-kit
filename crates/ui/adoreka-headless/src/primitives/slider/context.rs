//! Reactive state context and coordinate normalization helpers for [`super`].

use dioxus::prelude::*;

use crate::core::{dom, use_unique_id};

#[derive(Clone, Copy)]
pub(super) struct SliderCtx {
    pub value: Memo<f64>,
    pub set_value: Callback<f64>,
    pub range: Signal<Option<(f64, f64)>>,
    pub on_range_change: Callback<(f64, f64)>,
    pub track_id: Signal<String>,
    pub dragging: Signal<bool>,
    pub min: Signal<f64>,
    pub max: Signal<f64>,
    pub step: Signal<f64>,
    pub horizontal: Signal<bool>,
    pub disabled: ReadSignal<bool>,
}

impl SliderCtx {
    pub(super) fn normalize(min: f64, max: f64, step: f64) -> (f64, f64, f64) {
        let lo = if min.is_finite() { min } else { 0.0 };
        let hi = if max.is_finite() && max > lo { max } else { lo + 100.0 };
        let st = if step.is_finite() && step > 0.0 { step } else { 1.0 };
        (lo, hi, st)
    }

    pub(super) fn update_value(&mut self, index: usize, clamped: f64) {
        let current_range = *self.range.peek();
        if let Some((lo, hi)) = current_range {
            let pair = if index == 0 { (clamped.min(hi), hi) } else { (lo, clamped.max(lo)) };
            self.range.set(Some(pair));
            self.on_range_change.call(pair);
        } else {
            self.set_value.call(clamped);
        }
    }

    pub(super) fn clamp(&self, v: f64) -> f64 {
        let (min, max) = (*self.min.peek(), *self.max.peek());
        if v.is_finite() { v.clamp(min, max) } else { min }
    }

    pub(super) fn pct(&self, v: f64) -> f64 {
        let (min, max) = (*self.min.read(), *self.max.read());
        let span = max - min;
        if span <= 0.0 { 0.0 } else { ((v - min) / span).clamp(0.0, 1.0) * 100.0 }
    }

    pub(super) fn set_from_client(&mut self, client_x: f64, client_y: f64) {
        let Some((left, top, width, height)) = dom::get_element_rect(&self.track_id.peek()) else {
            return;
        };
        let (min, max, step, horiz) =
            (*self.min.peek(), *self.max.peek(), *self.step.peek(), *self.horizontal.peek());
        let ratio = if horiz && width > 0.0 {
            ((client_x - left) / width).clamp(0.0, 1.0)
        } else if !horiz && height > 0.0 {
            (1.0 - (client_y - top) / height).clamp(0.0, 1.0)
        } else {
            return;
        };
        let raw = min + ratio * (max - min);
        let snapped = self.clamp(((raw - min) / step).round() * step + min);
        let idx = self
            .range
            .peek()
            .map_or(0, |(lo, hi)| usize::from((snapped - lo).abs() > (snapped - hi).abs()));
        self.update_value(idx, snapped);
    }
}

pub(super) fn use_sync_slider_ctx(
    value: Memo<f64>,
    set_value: Callback<f64>,
    range: Signal<Option<(f64, f64)>>,
    on_range_change: Callback<(f64, f64)>,
    (min, max, step, horizontal): (f64, f64, f64, bool),
    disabled: ReadSignal<bool>,
) {
    let mut min_sig = use_signal(|| min);
    let mut max_sig = use_signal(|| max);
    let mut step_sig = use_signal(|| step);
    let mut horiz_sig = use_signal(|| horizontal);
    use_effect(use_reactive!(|(min, max, step, horizontal)| {
        if min_sig.peek().to_bits() != min.to_bits() {
            min_sig.set(min);
        }
        if max_sig.peek().to_bits() != max.to_bits() {
            max_sig.set(max);
        }
        if step_sig.peek().to_bits() != step.to_bits() {
            step_sig.set(step);
        }
        if *horiz_sig.peek() != horizontal {
            horiz_sig.set(horizontal);
        }
    }));
    let (track_id, dragging) = (use_unique_id(), use_signal(|| false));
    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        on_range_change,
        track_id,
        dragging,
        min: min_sig,
        max: max_sig,
        step: step_sig,
        horizontal: horiz_sig,
        disabled,
    });
}
