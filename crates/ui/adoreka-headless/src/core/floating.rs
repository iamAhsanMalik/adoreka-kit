//! Viewport-aware floating element positioning (flip + shift collision avoidance).
//!
//! Provides pure-Rust [`compute_floating_position`] usable across SSR, WASM, Desktop, and Blitz,
//! paired with [`use_floating`] which measures anchor/popup rects on `wasm32` via typed
//! `web_sys` APIs (zero `document::eval`).

use dioxus::prelude::*;

use crate::core::attributes::{ContentAlign, ContentSide};
#[cfg(target_arch = "wasm32")]
use crate::core::hooks::use_effect_with_cleanup;

/// Axis-aligned rectangle in viewport CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left edge in viewport pixels.
    pub x: f64,
    /// Top edge in viewport pixels.
    pub y: f64,
    /// Width in pixels.
    pub width: f64,
    /// Height in pixels.
    pub height: f64,
}

impl Rect {
    /// Returns a rectangle with finite, non-negative dimensions.
    #[must_use]
    pub fn sanitized(self) -> Self {
        Self {
            x: if self.x.is_finite() { self.x } else { 0.0 },
            y: if self.y.is_finite() { self.y } else { 0.0 },
            width: if self.width.is_finite() { self.width.max(0.0) } else { 0.0 },
            height: if self.height.is_finite() { self.height.max(0.0) } else { 0.0 },
        }
    }
}

/// Configuration controlling preferred placement, offsets, and viewport collision handling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatingOptions {
    /// Preferred side relative to the anchor.
    pub side: ContentSide,
    /// Alignment along the cross axis relative to the anchor.
    pub align: ContentAlign,
    /// Gap between the anchor and floating surface along the main axis (px).
    pub side_offset: f64,
    /// Shift along the cross axis (px).
    pub align_offset: f64,
    /// Minimum breathing room from viewport edges when flipping or shifting (px).
    pub collision_padding: f64,
    /// Flip to the opposite side when the preferred side overflows and opposite has more room.
    pub flip: bool,
    /// Clamp coordinates inside the padded viewport bounds along both axes.
    pub shift: bool,
}

impl Default for FloatingOptions {
    fn default() -> Self {
        Self {
            side: ContentSide::Bottom,
            align: ContentAlign::Center,
            side_offset: 6.0,
            align_offset: 0.0,
            collision_padding: 8.0,
            flip: true,
            shift: true,
        }
    }
}

/// Computed fixed-position coordinates, resolved side/align, and inline CSS declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct FloatingPlacement {
    /// Resolved viewport left coordinate in pixels.
    pub x: f64,
    /// Resolved viewport top coordinate in pixels.
    pub y: f64,
    /// Final side after optional collision flip.
    pub side: ContentSide,
    /// Alignment applied along the cross axis.
    pub align: ContentAlign,
    /// Inline fixed-position CSS style (`position:fixed;left:...px;top:...px;z-index:50;`).
    pub style: String,
}

fn finite_or(value: f64, fallback: f64) -> f64 {
    if value.is_finite() { value } else { fallback }
}

fn raw_position(
    anchor: Rect,
    floating: Rect,
    side: ContentSide,
    align: ContentAlign,
    side_offset: f64,
    align_offset: f64,
) -> (f64, f64) {
    let align_x = match align {
        ContentAlign::Start => anchor.x + align_offset,
        ContentAlign::Center => anchor.x + (anchor.width - floating.width) * 0.5 + align_offset,
        ContentAlign::End => anchor.x + anchor.width - floating.width + align_offset,
    };
    let align_y = match align {
        ContentAlign::Start => anchor.y + align_offset,
        ContentAlign::Center => anchor.y + (anchor.height - floating.height) * 0.5 + align_offset,
        ContentAlign::End => anchor.y + anchor.height - floating.height + align_offset,
    };
    match side {
        ContentSide::Top => (align_x, anchor.y - floating.height - side_offset),
        ContentSide::Bottom => (align_x, anchor.y + anchor.height + side_offset),
        ContentSide::Left => (anchor.x - floating.width - side_offset, align_y),
        ContentSide::Right => (anchor.x + anchor.width + side_offset, align_y),
    }
}

fn maybe_flip_side(
    anchor: Rect,
    floating: Rect,
    viewport: Rect,
    side: ContentSide,
    side_offset: f64,
    pad: f64,
) -> ContentSide {
    let top_space = anchor.y - viewport.y - pad - side_offset;
    let bot_space = (viewport.y + viewport.height) - (anchor.y + anchor.height) - pad - side_offset;
    let left_space = anchor.x - viewport.x - pad - side_offset;
    let right_space = (viewport.x + viewport.width) - (anchor.x + anchor.width) - pad - side_offset;

    match side {
        ContentSide::Top if floating.height > top_space && bot_space > top_space => {
            ContentSide::Bottom
        }
        ContentSide::Bottom if floating.height > bot_space && top_space > bot_space => {
            ContentSide::Top
        }
        ContentSide::Left if floating.width > left_space && right_space > left_space => {
            ContentSide::Right
        }
        ContentSide::Right if floating.width > right_space && left_space > right_space => {
            ContentSide::Left
        }
        _ => side,
    }
}

/// Computes a collision-aware viewport position for a floating surface anchored to `anchor`.
#[must_use]
pub fn compute_floating_position(
    anchor: Rect,
    floating: Rect,
    viewport: Rect,
    opts: FloatingOptions,
) -> FloatingPlacement {
    let a = anchor.sanitized();
    let f = floating.sanitized();
    let vp = viewport.sanitized();
    let side_offset = finite_or(opts.side_offset, 6.0);
    let align_offset = finite_or(opts.align_offset, 0.0);
    let pad = finite_or(opts.collision_padding, 8.0).max(0.0);

    let side =
        if opts.flip { maybe_flip_side(a, f, vp, opts.side, side_offset, pad) } else { opts.side };

    let (mut x, mut y) = raw_position(a, f, side, opts.align, side_offset, align_offset);

    if opts.shift {
        let min_x = vp.x + pad;
        let max_x = (vp.x + vp.width - f.width - pad).max(min_x);
        let min_y = vp.y + pad;
        let max_y = (vp.y + vp.height - f.height - pad).max(min_y);
        x = x.clamp(min_x, max_x);
        y = y.clamp(min_y, max_y);
    }

    let x = finite_or(x, 0.0);
    let y = finite_or(y, 0.0);
    let style = format!("position:fixed;left:{x:.1}px;top:{y:.1}px;z-index:50;");
    FloatingPlacement { x, y, side, align: opts.align, style }
}

/// Measures `anchor_id` and `popup_id` on `wasm32` when `open()` is true and updates on
/// window `resize` and capture-phase `scroll` events. Returns `None` on SSR/native/Blitz.
pub fn use_floating(
    open: Memo<bool>,
    anchor_id: Signal<String>,
    popup_id: Signal<String>,
    opts: FloatingOptions,
) -> Signal<Option<FloatingPlacement>> {
    #[cfg(target_arch = "wasm32")]
    let mut placement = use_signal(|| None::<FloatingPlacement>);
    #[cfg(not(target_arch = "wasm32"))]
    let placement = use_signal(|| None::<FloatingPlacement>);

    #[cfg(target_arch = "wasm32")]
    use_effect_with_cleanup(move || {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;
        use web_sys::{AddEventListenerOptions, Event, EventTarget};

        let is_open = open();
        let a_id = anchor_id.read().clone();
        let p_id = popup_id.read().clone();

        let mut measure = move || {
            let Some(win) = web_sys::window() else { return };
            let Some(doc) = win.document() else { return };
            let (Some(a_el), Some(p_el)) =
                (doc.get_element_by_id(&a_id), doc.get_element_by_id(&p_id))
            else {
                return;
            };
            let ar = a_el.get_bounding_client_rect();
            let pr = p_el.get_bounding_client_rect();
            let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
            let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(768.0);
            let next = compute_floating_position(
                Rect { x: ar.left(), y: ar.top(), width: ar.width(), height: ar.height() },
                Rect { x: pr.left(), y: pr.top(), width: pr.width(), height: pr.height() },
                Rect { x: 0.0, y: 0.0, width: vw, height: vh },
                opts,
            );
            if placement.peek().as_ref() != Some(&next) {
                placement.set(Some(next));
            }
        };

        let handle: Option<(EventTarget, Closure<dyn FnMut(Event)>)> = if !is_open {
            if placement.peek().is_some() {
                placement.set(None);
            }
            None
        } else {
            measure();
            web_sys::window().map(|win| {
                let target: EventTarget = win.into();
                let on_evt = Closure::<dyn FnMut(Event)>::new(move |_evt: Event| measure());
                let opts_ev = AddEventListenerOptions::new();
                opts_ev.set_capture(true);
                opts_ev.set_passive(true);
                let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
                    "scroll",
                    on_evt.as_ref().unchecked_ref(),
                    &opts_ev,
                );
                let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
                    "resize",
                    on_evt.as_ref().unchecked_ref(),
                    &opts_ev,
                );
                (target, on_evt)
            })
        };

        move || {
            if let Some((target, on_evt)) = handle {
                let _ = target.remove_event_listener_with_callback_and_bool(
                    "scroll",
                    on_evt.as_ref().unchecked_ref(),
                    true,
                );
                let _ = target.remove_event_listener_with_callback_and_bool(
                    "resize",
                    on_evt.as_ref().unchecked_ref(),
                    true,
                );
            }
        }
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (open, anchor_id, popup_id, opts);

    placement
}

#[cfg(test)]
// Tests assert exact computed pixel coordinates from deterministic rect inputs.
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    fn vp() -> Rect {
        Rect { x: 0.0, y: 0.0, width: 800.0, height: 600.0 }
    }

    #[test]
    fn flips_bottom_to_top_when_near_bottom_edge() {
        let anchor = Rect { x: 300.0, y: 550.0, width: 100.0, height: 32.0 };
        let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 120.0 };
        let res = compute_floating_position(anchor, popup, vp(), FloatingOptions::default());
        assert_eq!(res.side, ContentSide::Top);
        assert_eq!(res.y, 424.0);
        assert_eq!(res.x, 270.0);
    }

    #[test]
    fn flips_top_to_bottom_when_near_top_edge() {
        let anchor = Rect { x: 300.0, y: 12.0, width: 100.0, height: 32.0 };
        let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 120.0 };
        let opts = FloatingOptions { side: ContentSide::Top, ..FloatingOptions::default() };
        let res = compute_floating_position(anchor, popup, vp(), opts);
        assert_eq!(res.side, ContentSide::Bottom);
        assert_eq!(res.y, 50.0);
    }

    #[test]
    fn flips_left_to_right_when_near_left_edge() {
        let anchor = Rect { x: 10.0, y: 200.0, width: 80.0, height: 32.0 };
        let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 60.0 };
        let opts = FloatingOptions { side: ContentSide::Left, ..FloatingOptions::default() };
        let res = compute_floating_position(anchor, popup, vp(), opts);
        assert_eq!(res.side, ContentSide::Right);
        assert_eq!(res.x, 96.0);
    }

    #[test]
    fn aligns_start_center_end_and_shifts_inside_viewport() {
        let anchor = Rect { x: 20.0, y: 100.0, width: 80.0, height: 30.0 };
        let popup = Rect { x: 0.0, y: 0.0, width: 200.0, height: 40.0 };
        let start = compute_floating_position(
            anchor,
            popup,
            vp(),
            FloatingOptions { align: ContentAlign::Start, ..FloatingOptions::default() },
        );
        assert_eq!(start.x, 20.0);

        let end = compute_floating_position(
            anchor,
            popup,
            vp(),
            FloatingOptions { align: ContentAlign::End, ..FloatingOptions::default() },
        );
        assert_eq!(end.x, 8.0);
    }

    #[test]
    fn tiny_viewport_clamps_without_nan() {
        let tiny = Rect { x: 0.0, y: 0.0, width: 40.0, height: 40.0 };
        let anchor = Rect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };
        let popup = Rect { x: 0.0, y: 0.0, width: 200.0, height: 200.0 };
        let res = compute_floating_position(anchor, popup, tiny, FloatingOptions::default());
        assert!(res.x.is_finite() && res.y.is_finite());
        assert_eq!(res.x, 8.0);
        assert_eq!(res.y, 8.0);
    }
}
