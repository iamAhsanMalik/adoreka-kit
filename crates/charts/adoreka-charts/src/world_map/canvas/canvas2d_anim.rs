//! Optional `requestAnimationFrame` phase driver for `Canvas2D` animated routes and pulse markers.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adoreka_charts_core::world_map::ProjectedWorldScene;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;

type RafSlot = Rc<RefCell<Option<wasm_bindgen::closure::Closure<dyn FnMut(f64)>>>>;

struct AnimRafGuard {
    active: Rc<Cell<bool>>,
    raf_id: Rc<Cell<Option<i32>>>,
    cb_slot: RafSlot,
}

impl Drop for AnimRafGuard {
    fn drop(&mut self) {
        self.active.set(false);
        if let Some(id) = self.raf_id.take()
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
        *self.cb_slot.borrow_mut() = None;
    }
}

pub(super) fn scene_has_animations(scene: &ProjectedWorldScene) -> bool {
    scene.routes.iter().any(|r| r.animated) || scene.markers.iter().any(|m| m.pulse)
}

fn prefers_reduced_motion(win: &web_sys::Window) -> bool {
    win.match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|mql| mql.matches())
}

pub(super) fn use_canvas_anim_effect(
    is_canvas: bool,
    scene: Memo<Rc<ProjectedWorldScene>>,
    mut anim_phase: Signal<f64>,
) {
    let holder = use_hook(|| Rc::new(RefCell::new(None::<AnimRafGuard>)));
    let eff_holder = Rc::clone(&holder);
    use_effect(move || {
        let should_animate = is_canvas && scene_has_animations(&scene.read());
        if !should_animate {
            *eff_holder.borrow_mut() = None;
            return;
        }
        let Some(win) = web_sys::window() else { return };
        if prefers_reduced_motion(&win) {
            *eff_holder.borrow_mut() = None;
            return;
        }
        if eff_holder.borrow().as_ref().is_some_and(|g| g.active.get()) {
            return;
        }
        let active = Rc::new(Cell::new(true));
        let raf_id = Rc::new(Cell::new(None::<i32>));
        let cb_slot: RafSlot = Rc::new(RefCell::new(None));
        let start_ts = Cell::new(None::<f64>);
        let last_tick = Cell::new(0.0_f64);

        let active_cb = Rc::clone(&active);
        let raf_cb = Rc::clone(&raf_id);
        let slot_cb = Rc::clone(&cb_slot);
        let cb = wasm_bindgen::closure::Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
            raf_cb.set(None);
            if !active_cb.get() {
                return;
            }
            let t0 = if let Some(v) = start_ts.get() {
                v
            } else {
                start_ts.set(Some(ts));
                ts
            };
            // Throttle Canvas2D overlay animation updates to ~30 FPS for battery/CPU efficiency.
            if last_tick.get() == 0.0 || ts - last_tick.get() >= 32.0 {
                last_tick.set(ts);
                anim_phase.set(((ts - t0) / 1000.0).max(0.0));
            }
            if let Some(w) = web_sys::window()
                && let Some(ref f) = *slot_cb.borrow()
            {
                raf_cb.set(w.request_animation_frame(f.as_ref().unchecked_ref()).ok());
            }
        });
        raf_id.set(win.request_animation_frame(cb.as_ref().unchecked_ref()).ok());
        *cb_slot.borrow_mut() = Some(cb);
        *eff_holder.borrow_mut() = Some(AnimRafGuard { active, raf_id, cb_slot });
    });
}
