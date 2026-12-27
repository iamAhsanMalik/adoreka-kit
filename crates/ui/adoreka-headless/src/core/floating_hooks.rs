//! Reactive `wasm32` viewport-tracking hooks for [`super::floating`].

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use crate::core::attributes::{ContentAlign, ContentSide};
#[cfg(target_arch = "wasm32")]
use crate::core::hooks::use_effect_with_cleanup;

use super::{FloatingOptions, FloatingPlacement};
#[cfg(target_arch = "wasm32")]
use super::{Rect, compute_floating_position};

#[cfg(target_arch = "wasm32")]
fn attach_viewport_listeners(measure: impl FnMut() + 'static) -> impl FnOnce() + 'static {
    use std::cell::RefCell;
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    use web_sys::{AddEventListenerOptions, Event, EventTarget};

    let measure_cb: Rc<RefCell<dyn FnMut()>> = Rc::new(RefCell::new(measure));
    if let Ok(mut f) = measure_cb.try_borrow_mut() {
        f();
    }
    let handle = web_sys::window().map(|win| {
        let raf_cb = Rc::clone(&measure_cb);
        let raf_closure = Closure::<dyn FnMut()>::new(move || {
            if let Ok(mut f) = raf_cb.try_borrow_mut() {
                f();
            }
        });
        let raf_id = win.request_animation_frame(raf_closure.as_ref().unchecked_ref()).ok();
        let target: EventTarget = win.clone().into();
        let evt_cb = Rc::clone(&measure_cb);
        let on_evt = Closure::<dyn FnMut(Event)>::new(move |_evt: Event| {
            if let Ok(mut f) = evt_cb.try_borrow_mut() {
                f();
            }
        });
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
        (win, target, on_evt, raf_id, raf_closure)
    });

    move || {
        if let Some((win, target, on_evt, raf_id, _raf_closure)) = handle {
            if let Some(id) = raf_id {
                let _ = win.cancel_animation_frame(id);
            }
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
    let mut opts_sig = use_signal(|| opts);
    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive!(|(opts,)| {
        if *opts_sig.peek() != opts {
            opts_sig.set(opts);
        }
    }));

    #[cfg(target_arch = "wasm32")]
    use_effect_with_cleanup(move || {
        let is_open = open();
        let a_id = anchor_id.read().clone();
        let p_id = popup_id.read().clone();
        let current_opts = *opts_sig.read();
        let cleanup = if !is_open {
            if placement.peek().is_some() {
                placement.set(None);
            }
            None
        } else {
            Some(attach_viewport_listeners(move || {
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
                    current_opts,
                );
                if placement.peek().as_ref() != Some(&next) {
                    placement.set(Some(next));
                }
            }))
        };
        move || {
            if let Some(c) = cleanup {
                c();
            }
        }
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (open, anchor_id, popup_id, opts);

    placement
}

/// Measures `popup_id` against the real viewport on `wasm32` using a virtual 0×0 anchor at
/// `point` (ideal for right-click context menus). Returns `None` on SSR/native/Blitz.
pub fn use_floating_point(
    open: Memo<bool>,
    point: Signal<(f64, f64)>,
    popup_id: Signal<String>,
    collision_padding: f64,
) -> Signal<Option<FloatingPlacement>> {
    #[cfg(target_arch = "wasm32")]
    let mut placement = use_signal(|| None::<FloatingPlacement>);
    #[cfg(not(target_arch = "wasm32"))]
    let placement = use_signal(|| None::<FloatingPlacement>);

    #[cfg(target_arch = "wasm32")]
    let mut pad_sig = use_signal(|| collision_padding);
    #[cfg(target_arch = "wasm32")]
    use_effect(use_reactive!(|(collision_padding,)| {
        if pad_sig.peek().to_bits() != collision_padding.to_bits() {
            pad_sig.set(collision_padding);
        }
    }));

    #[cfg(target_arch = "wasm32")]
    use_effect_with_cleanup(move || {
        let is_open = open();
        let (px, py) = *point.read();
        let p_id = popup_id.read().clone();
        let current_pad = *pad_sig.read();
        let cleanup = if !is_open {
            if placement.peek().is_some() {
                placement.set(None);
            }
            None
        } else {
            let opts = FloatingOptions {
                side: ContentSide::Bottom,
                align: ContentAlign::Start,
                side_offset: 0.0,
                align_offset: 0.0,
                collision_padding: current_pad,
                flip: true,
                shift: true,
            };
            Some(attach_viewport_listeners(move || {
                let Some(win) = web_sys::window() else { return };
                let Some(doc) = win.document() else { return };
                let Some(p_el) = doc.get_element_by_id(&p_id) else { return };
                let pr = p_el.get_bounding_client_rect();
                let vw = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
                let vh = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(768.0);
                let next = compute_floating_position(
                    Rect { x: px, y: py, width: 0.0, height: 0.0 },
                    Rect { x: pr.left(), y: pr.top(), width: pr.width(), height: pr.height() },
                    Rect { x: 0.0, y: 0.0, width: vw, height: vh },
                    opts,
                );
                if placement.peek().as_ref() != Some(&next) {
                    placement.set(Some(next));
                }
            }))
        };
        move || {
            if let Some(c) = cleanup {
                c();
            }
        }
    });

    #[cfg(not(target_arch = "wasm32"))]
    let _ = (open, point, popup_id, collision_padding);

    placement
}
