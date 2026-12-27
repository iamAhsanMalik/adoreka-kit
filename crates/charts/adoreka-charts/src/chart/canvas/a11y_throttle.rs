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
    _closure: Option<Closure<dyn FnMut()>>,
}

impl FlushTimerGuard {
    fn clear(&mut self) {
        if let Some(id) = self.timer_id.take()
            && let Some(win) = web_sys::window()
        {
            win.clear_timeout_with_handle(id);
        }
        self._closure = None;
    }
}

impl Drop for FlushTimerGuard {
    fn drop(&mut self) {
        self.clear();
    }
}

pub(super) fn use_throttled_a11y_scene(
    scene_sig: Memo<Rc<SceneIr>>,
    initial: &Rc<SceneIr>,
) -> Rc<SceneIr> {
    let mut a11y_sig = use_signal(|| Rc::clone(initial));
    let last_ms = use_hook(|| Rc::new(Cell::new(f64::NEG_INFINITY)));
    let timer =
        use_hook(|| Rc::new(RefCell::new(FlushTimerGuard { timer_id: None, _closure: None })));
    let latest = use_hook(|| Rc::new(RefCell::new(Rc::clone(initial))));

    let last_eff = Rc::clone(&last_ms);
    let timer_eff = Rc::clone(&timer);
    let latest_eff = Rc::clone(&latest);
    use_effect(move || {
        let cur = Rc::clone(&scene_sig.read());
        *latest_eff.borrow_mut() = Rc::clone(&cur);
        let now = js_sys::Date::now();
        let elapsed = now - last_eff.get();
        if elapsed >= THROTTLE_MS {
            timer_eff.borrow_mut().clear();
            last_eff.set(now);
            if !Rc::ptr_eq(&*a11y_sig.peek(), &cur) {
                a11y_sig.set(cur);
            }
            return;
        }
        if timer_eff.borrow().timer_id.is_some() {
            return;
        }
        let delay_ms = (THROTTLE_MS - elapsed).clamp(16.0, THROTTLE_MS) as i32;
        let last_cb = Rc::clone(&last_eff);
        let timer_cb = Rc::clone(&timer_eff);
        let latest_cb = Rc::clone(&latest_eff);
        // Never drop `_closure` inside its own JS callback; only clear `timer_id` here and let
        // the next schedule or `Drop` release the closure cleanly.
        let closure: Closure<dyn FnMut()> = Closure::new(move || {
            last_cb.set(js_sys::Date::now());
            let next = Rc::clone(&latest_cb.borrow());
            if !Rc::ptr_eq(&*a11y_sig.peek(), &next) {
                a11y_sig.set(next);
            }
            timer_cb.borrow_mut().timer_id = None;
        });
        if let Some(win) = web_sys::window()
            && let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                delay_ms,
            )
        {
            let mut g = timer_eff.borrow_mut();
            g.timer_id = Some(id);
            g._closure = Some(closure);
        }
    });

    Rc::clone(&a11y_sig.read())
}
