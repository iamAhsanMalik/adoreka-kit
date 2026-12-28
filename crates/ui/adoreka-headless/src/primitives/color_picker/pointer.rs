//! Pointer geometry lookup and keyboard stepping helpers for `color_picker`.

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::color::HsvColor;
use crate::core::dom;

/// Maximum hue angle representable without wrapping back to `0.0` via `rem_euclid(360.0)`.
pub(super) const MAX_HUE: f64 = 359.0;

/// Resolves an element's bounding rect via `MountedData::get_client_rect` with DOM ID fallback.
pub(super) fn with_element_rect(
    mounted: CopyValue<Option<Rc<MountedData>>>,
    id_sig: Signal<String>,
    mut on_rect: impl FnMut(f64, f64, f64, f64) + 'static,
) {
    let node = mounted.try_peek().ok().and_then(|g| g.clone());
    let fallback_id = id_sig.peek().clone();
    if let Some(handle) = node {
        spawn(async move {
            let rect = match handle.get_client_rect().await {
                Ok(r) => Some((r.origin.x, r.origin.y, r.size.width, r.size.height)),
                Err(_) => dom::get_element_rect(&fallback_id),
            };
            if let Some((l, t, w, h)) = rect {
                on_rect(l, t, w, h);
            }
        });
    } else if let Some((l, t, w, h)) = dom::get_element_rect(&fallback_id) {
        on_rect(l, t, w, h);
    }
}

/// Captures pointer events on the element matching `id` on `wasm32`.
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

/// Releases pointer capture on the element matching `id` on `wasm32`.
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

/// Computes the next [`HsvColor`] for a 2D [`super::Area`] arrow-key press (`Shift` = 10x step).
pub(super) fn step_area_key(cur: HsvColor, key: &Key, shift: bool) -> Option<HsvColor> {
    let step = if shift { 0.5 } else { 0.05 };
    match key {
        Key::Named(NamedKey::ArrowRight) => Some(HsvColor::new(cur.h, cur.s + step, cur.v)),
        Key::Named(NamedKey::ArrowLeft) => Some(HsvColor::new(cur.h, cur.s - step, cur.v)),
        Key::Named(NamedKey::ArrowUp) => Some(HsvColor::new(cur.h, cur.s, cur.v + step)),
        Key::Named(NamedKey::ArrowDown) => Some(HsvColor::new(cur.h, cur.s, cur.v - step)),
        Key::Named(NamedKey::PageUp) => Some(HsvColor::new(cur.h, cur.s, cur.v + 0.2)),
        Key::Named(NamedKey::PageDown) => Some(HsvColor::new(cur.h, cur.s, cur.v - 0.2)),
        Key::Named(NamedKey::Home) => Some(HsvColor::new(cur.h, 0.0, cur.v)),
        Key::Named(NamedKey::End) => Some(HsvColor::new(cur.h, 1.0, cur.v)),
        _ => None,
    }
}

/// Computes the next hue angle for a [`super::HueSlider`] key press (`Shift` = 10x, `End` = 359).
pub(super) fn step_hue_key(cur_h: f64, key: &Key, shift: bool) -> Option<f64> {
    let step = if shift { 50.0 } else { 5.0 };
    match key {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => Some(cur_h + step),
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => Some(cur_h - step),
        Key::Named(NamedKey::PageUp) => Some((cur_h + 30.0).min(MAX_HUE)),
        Key::Named(NamedKey::PageDown) => Some((cur_h - 30.0).max(0.0)),
        Key::Named(NamedKey::Home) => Some(0.0),
        Key::Named(NamedKey::End) => Some(MAX_HUE),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hue_end_key_stops_at_359_without_wrapping() {
        let next = step_hue_key(120.0, &Key::Named(NamedKey::End), false);
        assert!(next.is_some_and(|h| (h - 359.0).abs() <= f64::EPSILON));
        let wrapped = HsvColor::new(next.unwrap_or(0.0), 1.0, 1.0);
        assert!((wrapped.h - 359.0).abs() <= f64::EPSILON);
    }

    #[test]
    fn shift_modifier_applies_10x_step_on_area_and_hue() {
        let base = HsvColor::new(100.0, 0.2, 0.2);
        let area_shift = step_area_key(base, &Key::Named(NamedKey::ArrowRight), true);
        assert!(area_shift.is_some_and(|c| (c.s - 0.7).abs() <= 1e-9));
        let area_plain = step_area_key(base, &Key::Named(NamedKey::ArrowUp), false);
        assert!(area_plain.is_some_and(|c| (c.v - 0.25).abs() <= 1e-9));

        let hue_shift = step_hue_key(100.0, &Key::Named(NamedKey::ArrowRight), true);
        assert!(hue_shift.is_some_and(|h| (h - 150.0).abs() <= f64::EPSILON));
        let hue_plain = step_hue_key(100.0, &Key::Named(NamedKey::ArrowLeft), false);
        assert!(hue_plain.is_some_and(|h| (h - 95.0).abs() <= f64::EPSILON));
    }

    #[test]
    fn area_and_hue_support_home_end_and_page_keys() {
        let base = HsvColor::new(100.0, 0.5, 0.5);
        assert!(
            step_area_key(base, &Key::Named(NamedKey::Home), false)
                .is_some_and(|c| c.s.abs() <= 1e-9)
        );
        assert!(
            step_area_key(base, &Key::Named(NamedKey::End), false)
                .is_some_and(|c| (c.s - 1.0).abs() <= 1e-9)
        );
        assert!(
            step_area_key(base, &Key::Named(NamedKey::PageUp), false)
                .is_some_and(|c| (c.v - 0.7).abs() <= 1e-9)
        );
        assert!(
            step_area_key(base, &Key::Named(NamedKey::PageDown), false)
                .is_some_and(|c| (c.v - 0.3).abs() <= 1e-9)
        );
        assert!(
            step_hue_key(350.0, &Key::Named(NamedKey::PageUp), false)
                .is_some_and(|h| (h - MAX_HUE).abs() <= f64::EPSILON)
        );
        assert!(
            step_hue_key(10.0, &Key::Named(NamedKey::PageDown), false)
                .is_some_and(|h| h.abs() <= f64::EPSILON)
        );
    }
}
