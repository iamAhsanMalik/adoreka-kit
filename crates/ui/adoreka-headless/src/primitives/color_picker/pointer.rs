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

/// Computes the next [`HsvColor`] for a 2D [`super::Area`] arrow-key press (`Shift` = 10x step).
pub(super) fn step_area_key(cur: HsvColor, key: &Key, shift: bool) -> Option<HsvColor> {
    let step = if shift { 0.5 } else { 0.05 };
    match key {
        Key::Named(NamedKey::ArrowRight) => Some(HsvColor::new(cur.h, cur.s + step, cur.v)),
        Key::Named(NamedKey::ArrowLeft) => Some(HsvColor::new(cur.h, cur.s - step, cur.v)),
        Key::Named(NamedKey::ArrowUp) => Some(HsvColor::new(cur.h, cur.s, cur.v + step)),
        Key::Named(NamedKey::ArrowDown) => Some(HsvColor::new(cur.h, cur.s, cur.v - step)),
        _ => None,
    }
}

/// Computes the next hue angle for a [`super::HueSlider`] key press (`Shift` = 10x, `End` = 359).
pub(super) fn step_hue_key(cur_h: f64, key: &Key, shift: bool) -> Option<f64> {
    let step = if shift { 50.0 } else { 5.0 };
    match key {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => Some(cur_h + step),
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => Some(cur_h - step),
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
}
