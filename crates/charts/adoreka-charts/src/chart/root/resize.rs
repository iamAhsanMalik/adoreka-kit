//! Optional `ResizeObserver` responsive width hook for `chart::Root`.

use dioxus::prelude::*;

pub(super) fn use_responsive_width(
    resolved_id: &str,
    responsive: ReadSignal<bool>,
) -> Signal<Option<f64>> {
    let measured_width = use_signal(|| None::<f64>);

    #[cfg(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map")))]
    {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;

        use wasm_bindgen::JsCast;

        use crate::chart::resize_observer::{RafClosureSlot, ResizeObserverGuard};

        let fig_id = format!("dx-chart-fig-{resolved_id}");
        let ro_holder = use_hook(|| Rc::new(RefCell::new(None::<ResizeObserverGuard>)));
        let ro_effect = Rc::clone(&ro_holder);
        let mut mw = measured_width;
        use_effect(move || {
            let enabled = *responsive.read();
            if !enabled {
                *ro_effect.borrow_mut() = None;
                if mw.peek().is_some() {
                    mw.set(None);
                }
                return;
            }
            if ro_effect.borrow().is_some() {
                return;
            }
            let Some(window) = web_sys::window() else {
                return;
            };
            let Some(doc) = window.document() else {
                return;
            };
            let Some(el) = doc.get_element_by_id(&fig_id) else {
                return;
            };
            let pending_w = Rc::new(Cell::new(None::<f64>));
            let raf_id = Rc::new(Cell::new(None::<i32>));
            let raf_cb_slot: RafClosureSlot = Rc::new(RefCell::new(None));

            let pending_flush = Rc::clone(&pending_w);
            let raf_id_flush = Rc::clone(&raf_id);
            let raf_closure = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                raf_id_flush.set(None);
                if let Some(w) = pending_flush.take() {
                    let changed =
                        mw.try_peek().is_ok_and(|g| g.is_none_or(|p| (p - w).abs() > 1.0));
                    if changed && let Ok(mut out) = mw.try_write() {
                        *out = Some(w);
                    }
                }
            });
            *raf_cb_slot.borrow_mut() = Some(raf_closure);

            let pending_obs = Rc::clone(&pending_w);
            let raf_id_obs = Rc::clone(&raf_id);
            let raf_cb_obs = Rc::clone(&raf_cb_slot);
            let cb = wasm_bindgen::closure::Closure::<
                dyn FnMut(js_sys::Array, web_sys::ResizeObserver),
            >::new(
                move |entries: js_sys::Array, _obs: web_sys::ResizeObserver| {
                    if let Ok(first) = entries.get(0).dyn_into::<web_sys::ResizeObserverEntry>() {
                        let w = first.content_rect().width();
                        if w.is_finite() && w > 60.0 {
                            let Ok(prev) = mw.try_peek().map(|g| *g) else {
                                return;
                            };
                            match prev {
                                None => {
                                    if let Ok(mut out) = mw.try_write() {
                                        *out = Some(w);
                                    }
                                }
                                Some(prev)
                                    if (prev - w).abs() <= 1.0 && pending_obs.get().is_none() => {}
                                Some(_) => {
                                    pending_obs.set(Some(w));
                                    if raf_id_obs.get().is_none()
                                        && let Some(win) = web_sys::window()
                                        && let Some(cb_ref) = raf_cb_obs.borrow().as_ref()
                                        && let Ok(id) = win.request_animation_frame(
                                            cb_ref.as_ref().unchecked_ref(),
                                        )
                                    {
                                        raf_id_obs.set(Some(id));
                                    }
                                }
                            }
                        }
                    }
                },
            );
            if let Ok(obs) = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()) {
                obs.observe(&el);
                *ro_effect.borrow_mut() =
                    Some(ResizeObserverGuard::new(obs, cb, raf_id, raf_cb_slot));
            }
        });
        let ro_drop = Rc::clone(&ro_holder);
        use_drop(move || {
            drop(ro_drop.borrow_mut().take());
        });
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "canvas")))]
    let _ = (resolved_id, responsive);

    measured_width
}
