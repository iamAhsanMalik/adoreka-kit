//! Document theme syncing and `requestAnimationFrame` fly-to / auto-rotate effects for `world_map::Root`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adoreka_charts_core::world_map::{MapCamera, MapProjection, MapTheme, interpolate_camera};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

use super::super::context::{FlyToState, wrap_lon};

type RafCallbackSlot = Rc<RefCell<Option<wasm_bindgen::closure::Closure<dyn FnMut(f64)>>>>;

struct RafGuard {
    active: Rc<Cell<bool>>,
    raf_id: Rc<Cell<Option<i32>>>,
    cb_slot: RafCallbackSlot,
}

impl Drop for RafGuard {
    fn drop(&mut self) {
        self.active.set(false);
        if let Some(id) = self.raf_id.take()
            && let Some(window) = web_sys::window()
        {
            let _ = window.cancel_animation_frame(id);
        }
        *self.cb_slot.borrow_mut() = None;
    }
}

pub(super) fn read_document_theme_attr() -> Option<String> {
    let doc = web_sys::window()?.document()?;
    if let Some(el) = doc.document_element()
        && let Some(val) = el.get_attribute("data-theme")
    {
        let norm = val.trim().to_ascii_lowercase();
        if norm == "light" || norm == "dark" {
            return Some(norm);
        }
    }
    None
}

pub(super) fn map_theme_for_doc_attr(attr: &str) -> Option<MapTheme> {
    match attr {
        "light" => Some(MapTheme::AppleLight),
        "dark" => Some(MapTheme::AppleDark),
        _ => None,
    }
}

fn prefers_reduced_motion(window: &web_sys::Window) -> bool {
    window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|mql| mql.matches())
}

pub(super) fn use_doc_theme_sync(
    auto_follow: bool,
    mut theme_sig: Signal<MapTheme>,
    theme_user_overridden: Signal<bool>,
) {
    let theme_tick = use_signal(|| 0u32);
    let _theme_guard = use_hook(move || {
        auto_follow.then(|| Rc::new(crate::chart::theme_bus::subscribe(theme_tick)))
    });
    let mut last_doc_theme = use_signal(read_document_theme_attr);
    use_effect(move || {
        if !auto_follow || *theme_user_overridden.read() {
            return;
        }
        let _ = *theme_tick.read();
        let current = read_document_theme_attr();
        if *last_doc_theme.peek() != current {
            last_doc_theme.set(current.clone());
            if !*theme_user_overridden.peek()
                && let Some(ref attr) = current
                && let Some(mapped) = map_theme_for_doc_attr(attr)
                && *theme_sig.peek() != mapped
            {
                theme_sig.set(mapped);
            }
        }
    });
}

pub(super) fn use_fly_to_effect(
    mut cam_fly: Signal<MapCamera>,
    mut fly_sig: Signal<Option<FlyToState>>,
    is_dragging: Signal<bool>,
    on_camera_change: Option<EventHandler<MapCamera>>,
) {
    let fly_raf = use_hook(|| Rc::new(RefCell::new(None::<RafGuard>)));
    let fly_eff = Rc::clone(&fly_raf);
    use_effect(move || {
        let Some(req) = *fly_sig.read() else {
            *fly_eff.borrow_mut() = None;
            return;
        };
        let Some(window) = web_sys::window() else {
            cam_fly.set(req.to);
            if let Some(cb) = on_camera_change {
                cb.call(req.to);
            }
            fly_sig.set(None);
            return;
        };
        if prefers_reduced_motion(&window) || req.duration_ms <= 0.0 {
            *fly_eff.borrow_mut() = None;
            cam_fly.set(req.to);
            if let Some(cb) = on_camera_change {
                cb.call(req.to);
            }
            fly_sig.set(None);
            return;
        }
        *fly_eff.borrow_mut() = None;

        let running = Rc::new(Cell::new(true));
        let raf_id = Rc::new(Cell::new(None::<i32>));
        let cb_slot: RafCallbackSlot = Rc::new(RefCell::new(None));
        let start_ts = Cell::new(None::<f64>);

        let running_cb = Rc::clone(&running);
        let raf_id_cb = Rc::clone(&raf_id);
        let slot_cb = Rc::clone(&cb_slot);
        let cb = wasm_bindgen::closure::Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
            raf_id_cb.set(None);
            if !running_cb.get() || fly_sig.peek().is_none() || *is_dragging.peek() {
                running_cb.set(false);
                if *is_dragging.peek() && fly_sig.peek().is_some() {
                    fly_sig.set(None);
                }
                return;
            }
            let t0 = if let Some(v) = start_ts.get() {
                v
            } else {
                start_ts.set(Some(ts));
                ts
            };
            let elapsed = (ts - t0).max(0.0);
            let progress = (elapsed / req.duration_ms).clamp(0.0, 1.0);
            let next_cam = interpolate_camera(req.from, req.to, progress);
            cam_fly.set(next_cam);
            if progress >= 1.0 {
                running_cb.set(false);
                if let Some(cb_h) = on_camera_change {
                    cb_h.call(next_cam);
                }
                fly_sig.set(None);
                return;
            }
            if let Some(win) = web_sys::window()
                && let Some(ref f) = *slot_cb.borrow()
            {
                raf_id_cb.set(win.request_animation_frame(f.as_ref().unchecked_ref()).ok());
            }
        });
        raf_id.set(window.request_animation_frame(cb.as_ref().unchecked_ref()).ok());
        *cb_slot.borrow_mut() = Some(cb);
        *fly_eff.borrow_mut() = Some(RafGuard { active: running, raf_id, cb_slot });
    });
}

pub(super) fn use_auto_rotate_effect(
    mut cam_rot: Signal<MapCamera>,
    rotate: Signal<bool>,
    is_dragging: Signal<bool>,
    fly_to_state: Signal<Option<FlyToState>>,
    proj_sig: Signal<MapProjection>,
) {
    let raf_holder = use_hook(|| Rc::new(RefCell::new(None::<RafGuard>)));
    let raf_eff = Rc::clone(&raf_holder);
    use_effect(move || {
        let active = *rotate.read()
            && !*is_dragging.read()
            && fly_to_state.read().is_none()
            && *proj_sig.read() == MapProjection::Globe;
        if !active {
            *raf_eff.borrow_mut() = None;
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        if prefers_reduced_motion(&window) {
            *raf_eff.borrow_mut() = None;
            return;
        }
        if raf_eff.borrow().as_ref().is_some_and(|g| g.active.get()) {
            return;
        }
        *raf_eff.borrow_mut() = None;

        let running = Rc::new(Cell::new(true));
        let raf_id = Rc::new(Cell::new(None::<i32>));
        let cb_slot: RafCallbackSlot = Rc::new(RefCell::new(None));
        let last_ts = Cell::new(0.0_f64);

        let running_cb = Rc::clone(&running);
        let raf_id_cb = Rc::clone(&raf_id);
        let slot_cb = Rc::clone(&cb_slot);
        let cb = wasm_bindgen::closure::Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
            raf_id_cb.set(None);
            if !running_cb.get() {
                return;
            }
            if !*rotate.peek()
                || *is_dragging.peek()
                || fly_to_state.peek().is_some()
                || *proj_sig.peek() != MapProjection::Globe
            {
                running_cb.set(false);
                return;
            }
            let prev = last_ts.get();
            // Cap step at ~30 FPS equivalent so rotation speed is independent of refresh rate.
            if prev == 0.0 || ts - prev >= 30.0 {
                let dt = if prev == 0.0 { 0.033 } else { ((ts - prev) / 1000.0).clamp(0.016, 0.1) };
                last_ts.set(ts);
                let mut c = *cam_rot.peek();
                c.lon = wrap_lon(c.lon + 9.0 * dt);
                cam_rot.set(c);
            }
            if let Some(win) = web_sys::window()
                && let Some(ref f) = *slot_cb.borrow()
            {
                raf_id_cb.set(win.request_animation_frame(f.as_ref().unchecked_ref()).ok());
            }
        });
        raf_id.set(window.request_animation_frame(cb.as_ref().unchecked_ref()).ok());
        *cb_slot.borrow_mut() = Some(cb);
        *raf_eff.borrow_mut() = Some(RafGuard { active: running, raf_id, cb_slot });
    });
}
