//! Browser `wasm32` DOM guards backed by typed `web_sys` APIs (zero `document::eval`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Document, DragEvent, Event, EventTarget, HtmlElement,
    HtmlImageElement, HtmlInputElement, KeyboardEvent, Node, Window,
};

use super::ImageLoadStatus;

thread_local! {
    static RETIRED_CLOSURES: RefCell<Vec<Closure<dyn FnMut()>>> =
        const { RefCell::new(Vec::new()) };
}

#[path = "dom_focus.rs"]
mod dom_focus;
pub(crate) use dom_focus::FocusTrapGuard;

pub(super) fn window() -> Option<Window> {
    web_sys::window()
}

pub(super) fn document() -> Option<Document> {
    window()?.document()
}

/// RAII handle that removes a DOM event listener when dropped.
pub(crate) struct EventListenerGuard {
    target: EventTarget,
    event_type: &'static str,
    capture: bool,
    closure: Option<Closure<dyn FnMut(Event)>>,
}

impl EventListenerGuard {
    pub(super) fn new(
        target: EventTarget,
        event_type: &'static str,
        capture: bool,
        passive: Option<bool>,
        handler: impl FnMut(Event) + 'static,
    ) -> Option<Self> {
        let closure = Closure::<dyn FnMut(Event)>::new(handler);
        let options = AddEventListenerOptions::new();
        options.set_capture(capture);
        if let Some(p) = passive {
            options.set_passive(p);
        }
        target
            .add_event_listener_with_callback_and_add_event_listener_options(
                event_type,
                closure.as_ref().unchecked_ref(),
                &options,
            )
            .ok()?;

        Some(Self { target, event_type, capture, closure: Some(closure) })
    }
}

impl Drop for EventListenerGuard {
    fn drop(&mut self) {
        if let Some(closure) = self.closure.take() {
            let _ = self.target.remove_event_listener_with_callback_and_bool(
                self.event_type,
                closure.as_ref().unchecked_ref(),
                self.capture,
            );
        }
    }
}

/// Holds multiple listener guards that detach together on drop.
pub(crate) struct ListenerGroup {
    _guards: Vec<EventListenerGuard>,
}

/// Attaches a document-level `keydown` listener matching `target_key`.
pub(crate) fn add_document_keydown_listener(
    target_key: &'static str,
    mut on_match: impl FnMut() + 'static,
) -> Option<EventListenerGuard> {
    let target: EventTarget = document()?.into();
    EventListenerGuard::new(target, "keydown", false, None, move |evt| {
        if let Ok(kb) = evt.dyn_into::<KeyboardEvent>()
            && !kb.is_composing()
            && !kb.default_prevented()
            && kb.key() == target_key
        {
            on_match();
        }
    })
}

/// Attaches a window-level keyboard shortcut listener.
pub(crate) fn add_window_shortcut_listener(
    target_key: &'static str,
    require_ctrl_or_meta: bool,
    mut on_match: impl FnMut() + 'static,
) -> Option<EventListenerGuard> {
    let target: EventTarget = window()?.into();
    EventListenerGuard::new(target, "keydown", false, None, move |evt| {
        if let Ok(kb) = evt.dyn_into::<KeyboardEvent>()
            && !kb.is_composing()
            && !kb.default_prevented()
        {
            let mod_ok = !require_ctrl_or_meta || kb.meta_key() || kb.ctrl_key();
            if mod_ok && kb.key() == target_key {
                kb.prevent_default();
                on_match();
            }
        }
    })
}

/// Fires `on_dismiss` when pointerdown or focusin lands outside `root_id`.
pub(crate) fn add_outside_dismiss_listener(
    root_id: String,
    on_dismiss: impl FnMut() + 'static,
) -> Option<ListenerGroup> {
    let doc = document()?;
    let target: EventTarget = doc.clone().into();
    let cb: Rc<RefCell<dyn FnMut()>> = Rc::new(RefCell::new(on_dismiss));

    let make = |doc: Document, root_id: String, cb: Rc<RefCell<dyn FnMut()>>| {
        move |evt: Event| {
            let Some(root) = doc.get_element_by_id(&root_id) else { return };
            let Some(target) = evt.target() else { return };
            let Ok(target_node) = target.dyn_into::<Node>() else { return };
            if !target_node.is_connected() {
                return;
            }
            if !root.contains(Some(&target_node))
                && let Ok(mut handler) = cb.try_borrow_mut()
            {
                handler();
            }
        }
    };

    let pointer = EventListenerGuard::new(
        target.clone(),
        "pointerdown",
        true,
        None,
        make(doc.clone(), root_id.clone(), Rc::clone(&cb)),
    )?;
    let focus = EventListenerGuard::new(target, "focusin", true, None, make(doc, root_id, cb))?;
    Some(ListenerGroup { _guards: vec![pointer, focus] })
}

/// Prevents background wheel/touchmove scrolling outside `root_id`.
pub(crate) fn add_outside_scroll_lock(root_id: String) -> Option<ListenerGroup> {
    let win = window()?;
    let doc = win.document()?;
    let target: EventTarget = win.into();

    let make = |doc: Document, root_id: String| {
        move |evt: Event| {
            let Some(root) = doc.get_element_by_id(&root_id) else { return };
            let node = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
            if !root.contains(node.as_ref()) {
                evt.prevent_default();
            }
        }
    };

    let wheel = EventListenerGuard::new(
        target.clone(),
        "wheel",
        true,
        Some(false),
        make(doc.clone(), root_id.clone()),
    )?;
    let touch =
        EventListenerGuard::new(target, "touchmove", true, Some(false), make(doc, root_id))?;
    Some(ListenerGroup { _guards: vec![wheel, touch] })
}

/// Syncs a hidden `<input type="checkbox">` element's `checked` and `indeterminate` flags.
pub(crate) fn sync_checkbox_input(id: &str, checked: bool, indeterminate: bool) {
    if let Some(el) = document().and_then(|d| d.get_element_by_id(id))
        && let Ok(input) = el.dyn_into::<HtmlInputElement>()
    {
        input.set_checked(checked);
        input.set_indeterminate(indeterminate);
    }
}

/// Inspects whether an `<img>` element already finished loading from cache.
pub(crate) fn check_image_complete(id: &str, expected_src: &str) -> ImageLoadStatus {
    let Some(img) = document()
        .and_then(|d| d.get_element_by_id(id))
        .and_then(|e| e.dyn_into::<HtmlImageElement>().ok())
    else {
        return ImageLoadStatus::Pending;
    };
    let matches = img.get_attribute("src").as_deref() == Some(expected_src)
        || img.current_src() == expected_src
        || img.src() == expected_src;
    if !matches || !img.complete() {
        ImageLoadStatus::Pending
    } else if img.natural_width() > 0 {
        ImageLoadStatus::Loaded
    } else {
        ImageLoadStatus::Error
    }
}

/// Attaches document-level dragover/drop/dragend listeners for drag-and-drop lists.
pub(crate) fn add_document_drag_drop_listener(
    mut on_drop: impl FnMut() + 'static,
    mut on_end: impl FnMut() + 'static,
) -> Option<ListenerGroup> {
    let target: EventTarget = document()?.into();
    let over = EventListenerGuard::new(target.clone(), "dragover", true, None, |evt| {
        evt.prevent_default();
        if let Ok(drag) = evt.dyn_into::<DragEvent>()
            && let Some(dt) = drag.data_transfer()
        {
            dt.set_drop_effect("move");
        }
    })?;
    let drop_g = EventListenerGuard::new(target.clone(), "drop", false, None, move |evt| {
        evt.prevent_default();
        on_drop();
    })?;
    let end_g = EventListenerGuard::new(target, "dragend", false, None, move |_| on_end())?;
    Some(ListenerGroup { _guards: vec![over, drop_g, end_g] })
}

thread_local! {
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

/// Focuses the HTML element matching `id` if present.
pub(crate) fn focus_element_by_id(id: &str) {
    if let Some(el) = document()
        .and_then(|d| d.get_element_by_id(id))
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// Returns `(left, top, width, height)` in viewport coordinates for the element matching `id`.
pub(crate) fn get_element_rect(id: &str) -> Option<(f64, f64, f64, f64)> {
    let rect = document()?.get_element_by_id(id)?.get_bounding_client_rect();
    Some((rect.left(), rect.top(), rect.width(), rect.height()))
}

/// Returns the current vertical scroll offset (`scrollTop`) of the element matching `id`.
pub(crate) fn get_scroll_top(id: &str) -> Option<f64> {
    Some(f64::from(document()?.get_element_by_id(id)?.scroll_top()))
}

/// Cancellable RAII timer guard that clears the browser timeout and frees its closure on drop.
pub(crate) struct TimeoutGuard {
    handle: i32,
    fired: Rc<Cell<bool>>,
    running: Rc<Cell<bool>>,
    closure: Option<Closure<dyn FnMut()>>,
}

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
    let retired =
        RETIRED_CLOSURES.with(|r| r.try_borrow_mut().map(|mut l| std::mem::take(&mut *l)).ok());
    drop(retired);
    let win = window()?;
    let fired = Rc::new(Cell::new(false));
    let running = Rc::new(Cell::new(false));
    let fired_cb = Rc::clone(&fired);
    let running_cb = Rc::clone(&running);
    let mut cell = Some(on_fire);
    let closure = Closure::<dyn FnMut()>::new(move || {
        fired_cb.set(true);
        running_cb.set(true);
        if let Some(f) = cell.take() {
            f();
        }
        running_cb.set(false);
    });
    let handle = win
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            ms.try_into().unwrap_or(i32::MAX),
        )
        .ok()?;
    Some(TimeoutGuard { handle, fired, running, closure: Some(closure) })
}
