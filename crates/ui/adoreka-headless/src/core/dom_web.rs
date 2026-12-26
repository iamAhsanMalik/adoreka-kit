//! Browser `wasm32` DOM guards backed by typed `web_sys` APIs (zero `document::eval`).

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{
    AddEventListenerOptions, Document, DragEvent, Element, Event, EventTarget, HtmlAnchorElement,
    HtmlElement, HtmlImageElement, HtmlInputElement, KeyboardEvent, Node, Window,
};

use super::ImageLoadStatus;

const FOCUSABLE_SELECTOR: &str =
    "a[href], input:not([type='hidden']), button, select, textarea, [tabindex]";

fn window() -> Option<Window> {
    web_sys::window()
}

fn document() -> Option<Document> {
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
    fn new(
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
        if let Ok(kb) = evt.dyn_into::<KeyboardEvent>() {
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
            let target_node = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
            if !root.contains(target_node.as_ref()) {
                (cb.borrow_mut())();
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
            let inside = doc.get_element_by_id(&root_id).is_some_and(|root| {
                let node = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
                root.contains(node.as_ref())
            });
            if !inside {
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

fn is_focusable(el: &HtmlElement) -> bool {
    if el.tab_index() < 0
        || el.has_attribute("disabled")
        || el.has_attribute("hidden")
        || el.has_attribute("inert")
        || el.get_attribute("aria-hidden").as_deref() == Some("true")
        || el.closest("[hidden], [aria-hidden='true'], [inert]").ok().flatten().is_some()
    {
        return false;
    }
    match el.tag_name().as_str() {
        "A" => el
            .dyn_ref::<HtmlAnchorElement>()
            .is_some_and(|a| !a.href().is_empty() && a.rel() != "ignore"),
        "INPUT" => el.dyn_ref::<HtmlInputElement>().is_some_and(|i| i.type_() != "hidden"),
        "BUTTON" | "SELECT" | "TEXTAREA" => true,
        _ => el.tab_index() >= 0,
    }
}

fn collect_focusable(container: &Element) -> Vec<HtmlElement> {
    let Ok(nodes) = container.query_selector_all(FOCUSABLE_SELECTOR) else {
        return Vec::new();
    };
    (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(is_focusable)
        .collect()
}

/// Pure-Rust RAII focus trap restoring focus to the prior element on drop.
pub(crate) struct FocusTrapGuard {
    restore_focus: Option<HtmlElement>,
    _keydown_guard: Option<EventListenerGuard>,
}

impl FocusTrapGuard {
    pub(crate) fn activate(container_id: &str) -> Option<Self> {
        let doc = document()?;
        let container = doc.get_element_by_id(container_id)?;
        let restore_focus = doc.active_element().and_then(|el| el.dyn_into::<HtmlElement>().ok());

        if let Some(first) = collect_focusable(&container).first() {
            let _ = first.focus();
        }

        let container_clone = container.clone();
        let doc_clone = doc;
        let keydown_guard =
            EventListenerGuard::new(container.into(), "keydown", false, None, move |evt| {
                let Ok(kb) = evt.dyn_into::<KeyboardEvent>() else { return };
                if kb.key() != "Tab" {
                    return;
                }
                let focusables = collect_focusable(&container_clone);
                if focusables.is_empty() {
                    return;
                }
                kb.prevent_default();
                let active = doc_clone.active_element();
                let cur = active.as_ref().and_then(|act| {
                    focusables.iter().position(|el| el.as_ref() as &Element == act)
                });
                let next = if kb.shift_key() {
                    match cur {
                        Some(0) | None => focusables.len() - 1,
                        Some(i) => i - 1,
                    }
                } else {
                    match cur {
                        Some(i) if i + 1 < focusables.len() => i + 1,
                        _ => 0,
                    }
                };
                let _ = focusables[next].focus();
            });

        Some(Self { restore_focus, _keydown_guard: keydown_guard })
    }
}

impl Drop for FocusTrapGuard {
    fn drop(&mut self) {
        if let Some(el) = self.restore_focus.take()
            && el.is_connected()
        {
            let _ = el.focus();
        }
    }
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
#[allow(dead_code)]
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
    let drop_g = EventListenerGuard::new(target.clone(), "drop", true, None, move |evt| {
        evt.prevent_default();
        on_drop();
    })?;
    let end_g = EventListenerGuard::new(target, "dragend", true, None, move |_| on_end())?;
    Some(ListenerGroup { _guards: vec![over, drop_g, end_g] })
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
