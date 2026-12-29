//! Trailing-edge 1 Hz throttle for `ChartA11yTable` updates on streaming charts.
//!
//! Ensures the screen-reader data table stays responsive during rapid live updates while
//! always flushing the final scene after streaming pauses.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adoreka_charts_core::SceneIr;
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

const THROTTLE_MS: f64 = 1000.0;

struct FlushTimerGuard {
    timer_id: Option<i32>,
    closure: Option<Closure<dyn FnMut()>>,
    disposed: bool,
}

impl FlushTimerGuard {
    fn clear(&mut self) {
        if let Some(id) = self.timer_id.take()
            && let Some(win) = web_sys::window()
        {
            win.clear_timeout_with_handle(id);
        }
        self.closure = None;
    }

    fn dispose(&mut self) {
        self.disposed = true;
        self.clear();
    }
}

impl Drop for FlushTimerGuard {
    fn drop(&mut self) {
        self.dispose();
    }
}

fn update_scene_if_changed(mut a11y_sig: Signal<Rc<SceneIr>>, next: Rc<SceneIr>) {
    let changed = a11y_sig.try_peek().is_ok_and(|cur| !Rc::ptr_eq(&*cur, &next));
    if changed && let Ok(mut w) = a11y_sig.try_write() {
        *w = next;
    }
}

pub(super) fn use_throttled_a11y_scene(
    scene_sig: Memo<Rc<SceneIr>>,
    initial: &Rc<SceneIr>,
) -> Rc<SceneIr> {
    let a11y_sig = use_signal(|| Rc::clone(initial));
    let last_ms = use_hook(|| Rc::new(Cell::new(f64::NEG_INFINITY)));
    let timer = use_hook(|| {
        Rc::new(RefCell::new(FlushTimerGuard { timer_id: None, closure: None, disposed: false }))
    });
    let latest = use_hook(|| Rc::new(RefCell::new(Rc::clone(initial))));

    let last_eff = Rc::clone(&last_ms);
    let timer_eff = Rc::clone(&timer);
    let latest_eff = Rc::clone(&latest);
    use_effect(move || {
        if timer_eff.borrow().disposed {
            return;
        }
        let cur = Rc::clone(&scene_sig.read());
        *latest_eff.borrow_mut() = Rc::clone(&cur);
        let now = js_sys::Date::now();
        let elapsed = now - last_eff.get();
        if elapsed >= THROTTLE_MS {
            timer_eff.borrow_mut().clear();
            last_eff.set(now);
            update_scene_if_changed(a11y_sig, cur);
            return;
        }
        if timer_eff.borrow().timer_id.is_some() {
            return;
        }
        let delay_ms = (THROTTLE_MS - elapsed).clamp(16.0, THROTTLE_MS) as i32;
        let last_cb = Rc::clone(&last_eff);
        // Hold only a `Weak` reference inside the JS closure to prevent an `Rc` cycle leak.
        let timer_weak = Rc::downgrade(&timer_eff);
        let latest_cb = Rc::clone(&latest_eff);
        // Never drop `_closure` inside its own JS callback; only clear `timer_id` here and let
        // the next schedule or `use_drop`/`Drop` release the closure cleanly.
        let closure: Closure<dyn FnMut()> = Closure::new(move || {
            let Some(timer_rc) = timer_weak.upgrade() else {
                return;
            };
            if timer_rc.borrow().disposed {
                return;
            }
            timer_rc.borrow_mut().timer_id = None;
            last_cb.set(js_sys::Date::now());
            let next = Rc::clone(&latest_cb.borrow());
            update_scene_if_changed(a11y_sig, next);
        });
        if let Some(win) = web_sys::window()
            && let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                delay_ms,
            )
        {
            let mut g = timer_eff.borrow_mut();
            g.timer_id = Some(id);
            g.closure = Some(closure);
        }
    });

    let timer_drop = Rc::clone(&timer);
    use_drop(move || {
        timer_drop.borrow_mut().dispose();
    });

    Rc::clone(&a11y_sig.read())
}
