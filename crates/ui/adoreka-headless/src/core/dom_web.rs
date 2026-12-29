//! Browser `wasm32` DOM guards backed by typed `web_sys` APIs (zero `document::eval`).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
#[cfg(any(feature = "core", feature = "media"))]
use web_sys::HtmlImageElement;
use web_sys::{
    AddEventListenerOptions, Document, Element, Event, EventTarget, HtmlElement, KeyboardEvent,
    Node, Window,
};
#[cfg(feature = "core")]
use web_sys::{DragEvent, HtmlInputElement};

#[cfg(any(feature = "core", feature = "media"))]
use super::ImageLoadStatus;

#[path = "dom_anim.rs"]
mod dom_anim;
#[path = "dom_focus.rs"]
mod dom_focus;
use dom_anim::focus_element_deferred;
pub(crate) use dom_anim::{ExitAnimationGuard, await_element_exit_animation};
#[cfg(any(feature = "core", feature = "data", feature = "enterprise"))]
pub(crate) use dom_anim::{TimeoutGuard, schedule_timeout};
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
        let cb = closure.as_ref().unchecked_ref();
        target
            .add_event_listener_with_callback_and_add_event_listener_options(
                event_type, cb, &options,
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
    EventListenerGuard::new(document()?.into(), "keydown", false, None, move |evt| {
        if let Ok(kb) = evt.dyn_into::<KeyboardEvent>()
            && !kb.is_composing()
            && !kb.default_prevented()
            && kb.key() == target_key
        {
            on_match();
        }
    })
}

fn is_editable_target(evt: &Event) -> bool {
    let Some(el) = evt.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
        return false;
    };
    if matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT") {
        return true;
    }
    if el.dyn_ref::<HtmlElement>().is_some_and(HtmlElement::is_content_editable) {
        return true;
    }
    el.closest("[contenteditable]:not([contenteditable='false'])").ok().flatten().is_some()
}

/// Attaches a window-level keyboard shortcut listener.
pub(crate) fn add_window_shortcut_listener(
    target_key: &'static str,
    require_ctrl_or_meta: bool,
    mut on_match: impl FnMut() + 'static,
) -> Option<EventListenerGuard> {
    EventListenerGuard::new(window()?.into(), "keydown", false, None, move |evt| {
        if let Ok(kb) = evt.dyn_into::<KeyboardEvent>()
            && !kb.is_composing()
            && !kb.default_prevented()
            && (!require_ctrl_or_meta || kb.meta_key() || kb.ctrl_key())
            && (require_ctrl_or_meta || !is_editable_target(kb.as_ref()))
            && kb.key().eq_ignore_ascii_case(target_key)
        {
            kb.prevent_default();
            on_match();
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
            if let Some(root) = doc.get_element_by_id(&root_id)
                && let Some(node) = evt.target().and_then(|t| t.dyn_into::<Node>().ok())
                && node.is_connected()
                && !root.contains(Some(&node))
                && let Ok(mut handler) = cb.try_borrow_mut()
            {
                handler();
            }
        }
    };
    let (d1, r1, cb1) = (doc.clone(), root_id.clone(), Rc::clone(&cb));
    let pointer =
        EventListenerGuard::new(target.clone(), "pointerdown", true, None, make(d1, r1, cb1))?;
    let focus = EventListenerGuard::new(target, "focusin", true, None, make(doc, root_id, cb))?;
    Some(ListenerGroup { _guards: vec![pointer, focus] })
}

/// Prevents background wheel/touchmove scrolling outside `root_id`.
pub(crate) fn add_outside_scroll_lock(root_id: &str) -> Option<ListenerGroup> {
    let win = window()?;
    let doc = win.document()?;
    let target: EventTarget = win.into();
    let guards = ["wheel", "touchmove"]
        .into_iter()
        .map(|ev| {
            let (doc, root_id) = (doc.clone(), root_id.to_owned());
            EventListenerGuard::new(target.clone(), ev, true, Some(false), move |evt| {
                if let Some(root) = doc.get_element_by_id(&root_id)
                    && !root.contains(evt.target().and_then(|t| t.dyn_into::<Node>().ok()).as_ref())
                {
                    evt.prevent_default();
                }
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(ListenerGroup { _guards: guards })
}

/// Syncs a hidden `<input type="checkbox">` element's `checked` and `indeterminate` flags.
#[cfg(feature = "core")]
pub(crate) fn sync_checkbox_input(id: &str, checked: bool, indeterminate: bool) {
    if let Some(el) = document().and_then(|d| d.get_element_by_id(id))
        && let Ok(input) = el.dyn_into::<HtmlInputElement>()
    {
        input.set_checked(checked);
        input.set_indeterminate(indeterminate);
    }
}

/// Inspects whether an `<img>` element already finished loading from cache.
#[cfg(any(feature = "core", feature = "media"))]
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
#[cfg(feature = "core")]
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

/// Captures pointer events for `pointer_id` on the element matching `el_id`.
// Shared DOM pointer-capture helper wired by pointer-drag primitives in sibling PR #60 groups.
#[allow(dead_code)]
pub(crate) fn set_pointer_capture(el_id: &str, pointer_id: i32) {
    if let Some(el) = document().and_then(|d| d.get_element_by_id(el_id)) {
        let _ = el.set_pointer_capture(pointer_id);
    }
}

/// Releases pointer capture for `pointer_id` on the element matching `el_id`.
// Shared DOM pointer-capture helper wired by pointer-drag primitives in sibling PR #60 groups.
#[allow(dead_code)]
pub(crate) fn release_pointer_capture(el_id: &str, pointer_id: i32) {
    if let Some(el) = document().and_then(|d| d.get_element_by_id(el_id)) {
        let _ = el.release_pointer_capture(pointer_id);
    }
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
#[cfg(any(feature = "core", feature = "media", feature = "enterprise"))]
pub(crate) fn get_element_rect(id: &str) -> Option<(f64, f64, f64, f64)> {
    let rect = document()?.get_element_by_id(id)?.get_bounding_client_rect();
    Some((rect.left(), rect.top(), rect.width(), rect.height()))
}

/// Returns the current vertical scroll offset (`scrollTop`) of the element matching `id`.
#[cfg(feature = "core")]
pub(crate) fn get_scroll_top(id: &str) -> Option<f64> {
    Some(f64::from(document()?.get_element_by_id(id)?.scroll_top()))
}
