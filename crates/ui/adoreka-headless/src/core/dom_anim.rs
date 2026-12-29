//! Browser `wasm32` timeout and exit-animation helpers for [`super::dom_web`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, EventTarget, HtmlElement};

use super::{EventListenerGuard, window};

thread_local! {
    static RETIRED_CLOSURES: RefCell<Vec<Closure<dyn FnMut()>>> = const { RefCell::new(Vec::new()) };
    static PENDING_FOCUS: RefCell<Option<TimeoutGuard>> = const { RefCell::new(None) };
}

/// Defers `el.focus()` to a fresh JS task so it cannot re-enter an active delegated event closure.
pub(super) fn focus_element_deferred(el: HtmlElement) {
    let guard = schedule_timeout(0, move || {
        if el.is_connected() {
            let _ = el.focus();
        }
    });
    PENDING_FOCUS.with(|slot| {
        if let Ok(mut cell) = slot.try_borrow_mut() {
            *cell = guard;
        }
    });
}

/// Cancellable RAII timer guard that clears the browser timeout and frees its closure on drop.
pub(crate) struct TimeoutGuard {
    handle: i32,
    fired: Rc<Cell<bool>>,
    running: Rc<Cell<bool>>,
    closure: Option<Closure<dyn FnMut()>>,
}

#[cfg(feature = "core")]
impl TimeoutGuard {
    /// Returns `true` after the scheduled timeout callback has started firing.
    pub(crate) fn is_fired(&self) -> bool {
        self.fired.get()
    }
}

impl Drop for TimeoutGuard {
    fn drop(&mut self) {
        if !self.fired.get()
            && let Some(win) = window()
        {
            win.clear_timeout_with_handle(self.handle);
        }
        if let Some(closure) = self.closure.take()
            && self.running.get()
        {
            RETIRED_CLOSURES.with(|retired| {
                if let Ok(mut list) = retired.try_borrow_mut() {
                    list.push(closure);
                }
            });
        }
    }
}

/// Schedules a cancellable one-shot browser timer invoking `on_fire` after `ms` milliseconds.
pub(crate) fn schedule_timeout(ms: u32, on_fire: impl FnOnce() + 'static) -> Option<TimeoutGuard> {
    let _ = RETIRED_CLOSURES.with(|r| r.try_borrow_mut().map(|mut l| std::mem::take(&mut *l)));
    let win = window()?;
    let (fired, running) = (Rc::new(Cell::new(false)), Rc::new(Cell::new(false)));
    let (fired_cb, running_cb) = (Rc::clone(&fired), Rc::clone(&running));
    let mut cell = Some(on_fire);
    let closure = Closure::<dyn FnMut()>::new(move || {
        fired_cb.set(true);
        running_cb.set(true);
        if let Some(f) = cell.take() {
            f();
        }
        running_cb.set(false);
    });
    let timeout_ms = ms.try_into().unwrap_or(i32::MAX);
    let cb = closure.as_ref().unchecked_ref();
    let handle = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb, timeout_ms).ok()?;
    Some(TimeoutGuard { handle, fired, running, closure: Some(closure) })
}

/// Holds exit animation/transition listeners and a safety timeout until completion or drop.
pub(crate) struct ExitAnimationGuard {
    _listeners: Vec<EventListenerGuard>,
    _timeout: TimeoutGuard,
}

fn has_active_animation_name(name: &str) -> bool {
    name.split(',').any(|tok| {
        let trimmed = tok.trim();
        !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("none")
    })
}

/// Inspects `el.getAnimations()` via reflection; returns `Some((count, has_transition))`.
fn inspect_web_animations(el: &Element) -> Option<(u32, bool)> {
    let get_anims = js_sys::Reflect::get(el, &JsValue::from_str("getAnimations")).ok()?;
    let func = get_anims.dyn_into::<js_sys::Function>().ok()?;
    let arr = func.call0(el).ok()?.dyn_into::<js_sys::Array>().ok()?;
    let len = arr.length();
    let tr_key = JsValue::from_str("transitionProperty");
    let has_transition =
        (0..len).any(|idx| js_sys::Reflect::has(&arr.get(idx), &tr_key).unwrap_or(false));
    Some((len, has_transition))
}

/// Waits for active CSS exit animations/transitions on `el` before running `on_done` once.
pub(crate) fn await_element_exit_animation(
    el: &Element,
    on_done: impl FnOnce() + 'static,
) -> Option<ExitAnimationGuard> {
    use crate::core::hooks::parse_max_css_duration_ms as parse_ms;
    let anim_info = inspect_web_animations(el);
    if matches!(anim_info, Some((0, _))) {
        return None;
    }
    let style = window()?.get_computed_style(el).ok().flatten()?;
    let prop = |name: &str| style.get_property_value(name).unwrap_or_default();
    let anim_ms = if has_active_animation_name(&prop("animation-name")) {
        parse_ms(&prop("animation-duration"), &prop("animation-delay"))
    } else {
        0
    };
    let trans_ms = if anim_info.is_some_and(|(_, has_tr)| has_tr) {
        parse_ms(&prop("transition-duration"), &prop("transition-delay"))
    } else {
        0
    };
    let total_ms = anim_ms.max(trans_ms);
    if total_ms == 0 {
        return None;
    }
    let (done, cb) = (Rc::new(Cell::new(false)), Rc::new(RefCell::new(Some(on_done))));
    let finish = {
        let (done, cb) = (Rc::clone(&done), Rc::clone(&cb));
        move || {
            if !done.replace(true)
                && let Some(f) = cb.try_borrow_mut().ok().and_then(|mut s| s.take())
            {
                f();
            }
        }
    };
    let target: EventTarget = el.clone().into();
    let listeners = ["animationend", "transitionend"]
        .into_iter()
        .filter_map(|ev| {
            let (f, self_t) = (finish.clone(), target.clone());
            EventListenerGuard::new(target.clone(), ev, false, None, move |e| {
                if e.target().as_ref() == Some(&self_t) {
                    f();
                }
            })
        })
        .collect();
    let timeout = schedule_timeout(total_ms.saturating_add(50), finish)?;
    Some(ExitAnimationGuard { _listeners: listeners, _timeout: timeout })
}
