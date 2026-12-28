//! Browser `wasm32` RAII focus trap helper for [`super::dom_web`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlAnchorElement, HtmlElement, HtmlInputElement, KeyboardEvent, Node};

thread_local! {
    static FOCUS_TRAP_STACK: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

fn next_trap_id() -> usize {
    static NEXT_TRAP_ID: AtomicUsize = AtomicUsize::new(1);
    NEXT_TRAP_ID.fetch_add(1, Ordering::Relaxed)
}

fn is_top_trap(trap_id: usize) -> bool {
    FOCUS_TRAP_STACK
        .with(|stack| stack.try_borrow().ok().and_then(|v| v.last().copied()) == Some(trap_id))
}

use super::{EventListenerGuard, document, focus_element_deferred, window};

const FOCUSABLE_SELECTOR: &str = "a[href], input:not([type='hidden']), button, select, textarea, summary, [contenteditable]:not([contenteditable='false']), iframe, [tabindex]";

fn is_rendered_visible(el: &Element) -> bool {
    let Some(win) = window() else {
        return true;
    };
    let mut cur = Some(el.clone());
    while let Some(node) = cur {
        if let Some(style) = win.get_computed_style(&node).ok().flatten()
            && (style.get_property_value("display").ok().as_deref() == Some("none")
                || style.get_property_value("visibility").ok().as_deref() == Some("hidden"))
        {
            return false;
        }
        cur = node.parent_element();
    }
    true
}

fn is_focusable(el: &HtmlElement) -> bool {
    if el.tab_index() < 0
        || el.has_attribute("disabled")
        || el.matches(":disabled").unwrap_or(false)
        || el.has_attribute("hidden")
        || el.has_attribute("inert")
        || el.get_attribute("aria-hidden").as_deref() == Some("true")
        || el.closest("[hidden], [aria-hidden='true'], [inert]").ok().flatten().is_some()
    {
        return false;
    }
    if !is_rendered_visible(el) {
        return false;
    }
    match el.tag_name().as_str() {
        "A" => el
            .dyn_ref::<HtmlAnchorElement>()
            .is_some_and(|a| !a.href().is_empty() && a.rel() != "ignore"),
        "INPUT" => el.dyn_ref::<HtmlInputElement>().is_some_and(|i| i.type_() != "hidden"),
        "BUTTON" | "SELECT" | "TEXTAREA" | "SUMMARY" | "IFRAME" => true,
        _ => el.is_content_editable() || el.tab_index() >= 0,
    }
}

fn collect_focusable(container: &Element) -> Vec<HtmlElement> {
    let Ok(nodes) = container.query_selector_all(FOCUSABLE_SELECTOR) else { return Vec::new() };
    (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(is_focusable)
        .collect()
}

fn pick_initial_focus(list: &[HtmlElement]) -> Option<&HtmlElement> {
    list.iter().find(|el| el.has_attribute("autofocus")).or_else(|| list.first())
}

fn focus_first_or_container(container: &Element) {
    let list = collect_focusable(container);
    if let Some(first) = pick_initial_focus(&list) {
        let _ = first.focus();
    } else if let Some(host) = container.dyn_ref::<HtmlElement>() {
        let _ = host.focus();
    }
}

fn focus_first_or_container_deferred(container: &Element) {
    let list = collect_focusable(container);
    if let Some(first) = pick_initial_focus(&list) {
        focus_element_deferred(first.clone());
    } else if let Some(host) = container.dyn_ref::<HtmlElement>() {
        focus_element_deferred(host.clone());
    }
}

/// Pure-Rust LIFO RAII focus trap restoring focus to the prior element on drop.
pub(crate) struct FocusTrapGuard {
    trap_id: usize,
    restore_focus: Option<HtmlElement>,
    guards: Vec<EventListenerGuard>,
}

impl FocusTrapGuard {
    pub(crate) fn activate(container_id: &str) -> Option<Self> {
        let doc = document()?;
        let container = doc.get_element_by_id(container_id)?;
        let restore_focus = doc.active_element().and_then(|el| el.dyn_into::<HtmlElement>().ok());
        let trap_id = next_trap_id();
        FOCUS_TRAP_STACK.with(|stack| {
            if let Ok(mut list) = stack.try_borrow_mut() {
                list.push(trap_id);
            }
        });
        focus_first_or_container(&container);
        let mut guards = Vec::new();
        let (c_key, d_key) = (container.clone(), doc.clone());
        if let Some(g) =
            EventListenerGuard::new(container.clone().into(), "keydown", false, None, move |evt| {
                if !is_top_trap(trap_id) {
                    return;
                }
                let Ok(kb) = evt.dyn_into::<KeyboardEvent>() else { return };
                if kb.key() != "Tab" {
                    return;
                }
                let focusables = collect_focusable(&c_key);
                kb.prevent_default();
                if focusables.is_empty() {
                    if let Some(host) = c_key.dyn_ref::<HtmlElement>() {
                        let _ = host.focus();
                    }
                    return;
                }
                let active = d_key.active_element();
                let cur = active.as_ref().and_then(|act| {
                    focusables.iter().position(|el| el.as_ref() as &Element == act)
                });
                let next = if kb.shift_key() {
                    cur.filter(|&i| i > 0).map_or(focusables.len() - 1, |i| i - 1)
                } else {
                    cur.filter(|&i| i + 1 < focusables.len()).map_or(0, |i| i + 1)
                };
                if let Some(el) = focusables.get(next) {
                    let _ = el.focus();
                }
            })
        {
            guards.push(g);
        }
        let c_focus = container;
        let refocusing = Rc::new(Cell::new(false));
        if let Some(g) = EventListenerGuard::new(doc.into(), "focusin", true, None, move |evt| {
            if !is_top_trap(trap_id) || refocusing.get() {
                return;
            }
            let target = evt.target().and_then(|t| t.dyn_into::<Node>().ok());
            if !c_focus.contains(target.as_ref()) {
                refocusing.set(true);
                focus_first_or_container_deferred(&c_focus);
                refocusing.set(false);
            }
        }) {
            guards.push(g);
        }
        Some(Self { trap_id, restore_focus, guards })
    }
}

impl Drop for FocusTrapGuard {
    fn drop(&mut self) {
        let was_top = is_top_trap(self.trap_id);
        FOCUS_TRAP_STACK.with(|stack| {
            if let Ok(mut list) = stack.try_borrow_mut() {
                list.retain(|&id| id != self.trap_id);
            }
        });
        // Detach listeners before restoring focus so `el.focus()` cannot re-enter the trap.
        self.guards.clear();
        if was_top
            && let Some(el) = self.restore_focus.take()
            && el.is_connected()
        {
            focus_element_deferred(el);
        }
    }
}
