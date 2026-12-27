//! Shared RAII guard for `web_sys::ResizeObserver` + coalesced `requestAnimationFrame` callback.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::closure::Closure;

pub(crate) type RafClosureSlot = Rc<RefCell<Option<Closure<dyn FnMut()>>>>;
pub(crate) type ResizeCallback = Closure<dyn FnMut(js_sys::Array, web_sys::ResizeObserver)>;

pub(crate) struct ResizeObserverGuard {
    observer: Option<web_sys::ResizeObserver>,
    _cb: Option<ResizeCallback>,
    raf_id: Rc<Cell<Option<i32>>>,
    _raf_cb: RafClosureSlot,
}

impl ResizeObserverGuard {
    pub(crate) fn new(
        observer: web_sys::ResizeObserver,
        cb: ResizeCallback,
        raf_id: Rc<Cell<Option<i32>>>,
        raf_cb: RafClosureSlot,
    ) -> Self {
        Self { observer: Some(observer), _cb: Some(cb), raf_id, _raf_cb: raf_cb }
    }
}

impl Drop for ResizeObserverGuard {
    fn drop(&mut self) {
        if let Some(obs) = self.observer.take() {
            obs.disconnect();
        }
        if let Some(id) = self.raf_id.take()
            && let Some(win) = web_sys::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
        *self._raf_cb.borrow_mut() = None;
        self._cb = None;
    }
}
