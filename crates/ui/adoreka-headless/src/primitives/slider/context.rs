//! Reactive state context and coordinate normalization helpers for [`super`].

use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

use crate::core::{dom, use_unique_id};

#[derive(Clone, Copy)]
pub(super) struct SliderCtx {
    pub value: Memo<f64>,
    pub set_value: Callback<f64>,
    pub range: Memo<Option<(f64, f64)>>,
    pub set_range: Callback<(f64, f64)>,
    pub track_id: Signal<String>,
    pub track_mounted: CopyValue<Option<Rc<MountedData>>>,
    pub thumb_mounted: CopyValue<HashMap<usize, Rc<MountedData>>>,
    pub dragging: Signal<bool>,
    pub active_thumb: Signal<Option<usize>>,
    pub min: Signal<f64>,
    pub max: Signal<f64>,
    pub step: Signal<f64>,
    pub horizontal: Signal<bool>,
    pub disabled: ReadSignal<bool>,
}

/// Computes the normalized pointer ratio in `[0.0, 1.0]` inside a track bounding rectangle.
pub(super) fn ratio_from_rect(
    client_x: f64,
    client_y: f64,
    rect: (f64, f64, f64, f64),
    horizontal: bool,
) -> Option<f64> {
    let (left, top, width, height) = rect;
    if horizontal && width > 0.0 {
        Some(((client_x - left) / width).clamp(0.0, 1.0))
    } else if !horizontal && height > 0.0 {
        Some((1.0 - (client_y - top) / height).clamp(0.0, 1.0))
    } else {
        None
    }
}

/// Chooses the active thumb index, preserving an existing lock so colliding thumbs never strand.
pub(super) fn choose_active_thumb(
    locked: Option<usize>,
    range: Option<(f64, f64)>,
    snapped: f64,
) -> usize {
    if let Some(idx) = locked {
        return idx;
    }
    range.map_or(0, |(lo, hi)| {
        if (hi - lo).abs() <= f64::EPSILON {
            return usize::from(snapped > lo);
        }
        usize::from((snapped - lo).abs() > (snapped - hi).abs())
    })
}

/// Rounds floating-point slider step arithmetic to eliminate IEEE-754 noise.
pub(super) fn round_step(v: f64) -> f64 {
    ((v * 1e9).round() / 1e9) + 0.0
}

pub(super) fn capture_pointer(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.set_pointer_capture(pointer_id);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

pub(super) fn release_pointer(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.release_pointer_capture(pointer_id);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

impl SliderCtx {
    pub(super) fn normalize(min: f64, max: f64, step: f64) -> (f64, f64, f64) {
        let lo = if min.is_finite() { min } else { 0.0 };
        let hi = if max.is_finite() && max > lo { max } else { lo + 100.0 };
        let st = if step.is_finite() && step > 0.0 { step } else { 1.0 };
        (lo, hi, st)
    }

    pub(super) fn thumb_id(self, index: usize) -> String {
        let tid = self.track_id.read();
        format!("{tid}-thumb-{index}")
    }

    pub(super) fn register_track_mounted(mut self, data: Rc<MountedData>) {
        if let Ok(mut slot) = self.track_mounted.try_write() {
            *slot = Some(data);
        }
    }

    pub(super) fn register_thumb_mounted(mut self, index: usize, data: Rc<MountedData>) {
        if let Ok(mut map) = self.thumb_mounted.try_write() {
            map.insert(index, data);
        }
    }

    pub(super) fn unregister_thumb_mounted(mut self, index: usize) {
        if let Ok(mut map) = self.thumb_mounted.try_write() {
            map.remove(&index);
        }
    }

    pub(super) fn focus_thumb(self, index: usize) {
        let mounted = self.thumb_mounted.try_peek().ok().and_then(|m| m.get(&index).cloned());
        let id = format!("{}-thumb-{index}", self.track_id.peek());
        dom::focus_mounted(mounted, &id);
    }

    pub(super) fn clear_drag(mut self) {
        self.dragging.set(false);
        self.active_thumb.set(None);
    }

    pub(super) fn update_value(&mut self, index: usize, clamped: f64) {
        if let Some((lo, hi)) = *self.range.peek() {
            let pair = if index == 0 { (clamped.min(hi), hi) } else { (lo, clamped.max(lo)) };
            self.set_range.call(pair);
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

    pub(super) fn apply_pointer_rect(
        mut self,
        client_x: f64,
        client_y: f64,
        rect: (f64, f64, f64, f64),
        focus_on_apply: bool,
    ) {
        let (min, max, step, horiz) =
            (*self.min.peek(), *self.max.peek(), *self.step.peek(), *self.horizontal.peek());
        let Some(ratio) = ratio_from_rect(client_x, client_y, rect, horiz) else {
            return;
        };
        let raw = min + ratio * (max - min);
        let snapped = self.clamp(round_step(((raw - min) / step).round() * step + min));
        let locked = *self.active_thumb.peek();
        let idx = choose_active_thumb(locked, *self.range.peek(), snapped);
        if locked.is_none() && *self.dragging.peek() {
            self.active_thumb.set(Some(idx));
        }
        self.update_value(idx, snapped);
        if focus_on_apply {
            self.focus_thumb(idx);
        }
    }

    pub(super) fn set_from_client(self, client_x: f64, client_y: f64, focus_on_apply: bool) {
        let mounted = self.track_mounted.try_peek().ok().and_then(|g| g.clone());
        let tid = self.track_id.peek().clone();
        if let Some(node) = mounted {
            spawn(async move {
                let rect = match node.get_client_rect().await {
                    Ok(r) => Some((r.origin.x, r.origin.y, r.size.width, r.size.height)),
                    Err(_) => dom::get_element_rect(&tid),
                };
                if let Some(r) = rect {
                    self.apply_pointer_rect(client_x, client_y, r, focus_on_apply);
                }
            });
        } else if let Some(rect) = dom::get_element_rect(&tid) {
            self.apply_pointer_rect(client_x, client_y, rect, focus_on_apply);
        }
    }
}

pub(super) fn use_sync_slider_ctx(
    value: Memo<f64>,
    set_value: Callback<f64>,
    range: Memo<Option<(f64, f64)>>,
    set_range: Callback<(f64, f64)>,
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
    let track_id = use_unique_id();
    let track_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    let thumb_mounted = use_hook(|| CopyValue::new(HashMap::new()));
    let dragging = use_signal(|| false);
    let active_thumb = use_signal(|| None::<usize>);
    use_context_provider(|| SliderCtx {
        value,
        set_value,
        range,
        set_range,
        track_id,
        track_mounted,
        thumb_mounted,
        dragging,
        active_thumb,
        min: min_sig,
        max: max_sig,
        step: step_sig,
        horizontal: horiz_sig,
        disabled,
    });
}

#[cfg(test)]
mod tests {
    use super::{choose_active_thumb, ratio_from_rect, round_step};

    #[test]
    fn active_thumb_lock_preserves_colliding_range_thumb() {
        assert_eq!(choose_active_thumb(Some(0), Some((50.0, 50.0)), 90.0), 0);
        assert_eq!(choose_active_thumb(Some(1), Some((50.0, 50.0)), 10.0), 1);
        assert_eq!(choose_active_thumb(None, Some((20.0, 80.0)), 25.0), 0);
        assert_eq!(choose_active_thumb(None, Some((20.0, 80.0)), 75.0), 1);
        assert_eq!(choose_active_thumb(None, Some((50.0, 50.0)), 60.0), 1);
        assert_eq!(choose_active_thumb(None, Some((50.0, 50.0)), 40.0), 0);
        assert_eq!(choose_active_thumb(None, None, 42.0), 0);
    }

    #[test]
    fn round_step_removes_ieee754_noise() {
        let noisy = 0.1_f64 + 0.2_f64;
        assert!((round_step(noisy) - 0.3_f64).abs() <= f64::EPSILON);
        assert!(!round_step(-0.0_f64).is_sign_negative());
    }

    #[test]
    fn ratio_from_rect_handles_axes_and_zero_size() {
        let h = ratio_from_rect(50.0, 0.0, (0.0, 0.0, 100.0, 20.0), true);
        assert!(h.is_some_and(|v| (v - 0.5).abs() <= f64::EPSILON));
        let v = ratio_from_rect(0.0, 25.0, (0.0, 0.0, 20.0, 100.0), false);
        assert!(v.is_some_and(|val| (val - 0.75).abs() <= f64::EPSILON));
        assert_eq!(ratio_from_rect(10.0, 10.0, (0.0, 0.0, 0.0, 0.0), true), None);
    }
}
