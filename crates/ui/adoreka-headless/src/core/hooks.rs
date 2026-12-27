//! Reactive hooks for unique IDs, controlled state, Escape stacks, focus traps, and dismissal.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::dom;

/// Generates a runtime-unique DOM ID prefixed with `"adk-"`.
pub fn use_unique_id() -> Signal<String> {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

    let initial = use_hook(|| {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("adk-{id}")
    });
    use_signal(|| initial)
}

/// Prefers a caller-provided ID when present, falling back to `gen_id`.
pub fn use_id_or<T: Clone + PartialEq + 'static>(
    mut gen_id: Signal<T>,
    user_id: ReadSignal<Option<T>>,
) -> Memo<T> {
    use_effect(move || {
        if let Some(id) = user_id() {
            gen_id.set(id);
        }
    });

    use_memo(move || user_id().unwrap_or_else(|| gen_id.peek().clone()))
}

/// Bundles controlled `value`, fallback `default`, and `on_change` callback props.
#[derive(Clone, Copy)]
pub struct Controlled<T: Clone + PartialEq + 'static> {
    /// Optional externally controlled value.
    pub value: ReadSignal<Option<T>>,
    /// Initial fallback value when uncontrolled.
    pub default: ReadSignal<T>,
    /// Callback invoked when state changes.
    pub on_change: Callback<T>,
}

/// Allows any component state to operate in either controlled or uncontrolled mode.
pub fn use_controlled<T: Clone + PartialEq + 'static>(
    prop: ReadSignal<Option<T>>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>) {
    let mut internal = use_signal(|| prop.cloned().unwrap_or(default));
    let value = use_memo(move || prop.cloned().unwrap_or_else(&*internal));

    let set_value = use_callback(move |next: T| {
        if prop.peek().is_none() {
            internal.set(next.clone());
        }
        on_change.call(next);
    });

    (value, set_value)
}

/// Runs a reactive effect that executes its returned cleanup on re-run and unmount.
pub fn use_effect_with_cleanup<F, C>(mut effect: F)
where
    F: FnMut() -> C + 'static,
    C: FnOnce() + 'static,
{
    let mut cleanup = use_hook(|| CopyValue::new(None::<C>));
    use_effect(move || {
        if let Some(prev) = cleanup.take() {
            prev();
        }
        cleanup.set(Some(effect()));
    });
    use_drop(move || {
        if let Some(prev) = cleanup.take() {
            prev();
        }
    });
}

/// Registers a global Escape listener so open overlays dismiss on Escape regardless of focus.
pub fn use_global_escape_listener(on_escape: impl FnMut() + Clone + 'static) {
    use_global_keydown_listener("Escape", on_escape);
}

thread_local! {
    static DISMISS_STACK: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

fn next_layer_id() -> usize {
    static NEXT_LAYER_ID: AtomicUsize = AtomicUsize::new(1);
    NEXT_LAYER_ID.fetch_add(1, Ordering::Relaxed)
}

/// Registers a LIFO Escape dismissal handler active only while this overlay is topmost.
pub fn use_escape_layer(
    active: impl Readable<Target = bool> + Copy + 'static,
    on_escape: impl FnMut() + Clone + 'static,
) {
    let layer_id = use_hook(next_layer_id);
    use_effect_with_cleanup(move || {
        let guard = if active.cloned() {
            DISMISS_STACK.with(|stack| stack.borrow_mut().push(layer_id));
            let mut handler = on_escape.clone();
            dom::add_document_keydown_listener("Escape", move || {
                let is_top =
                    DISMISS_STACK.with(|stack| stack.borrow().last().copied() == Some(layer_id));
                if is_top {
                    handler();
                }
            })
        } else {
            None
        };
        move || {
            DISMISS_STACK.with(|stack| stack.borrow_mut().retain(|&id| id != layer_id));
            drop(guard);
        }
    });
}

/// Registers a document-level `keydown` listener for `key` (zero `document::eval`).
pub fn use_global_keydown_listener(key: &'static str, on_match: impl FnMut() + Clone + 'static) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_document_keydown_listener(key, on_match.clone());
        move || drop(guard)
    });
}

/// Registers a window-level keyboard shortcut listener (zero `document::eval`).
pub fn use_global_shortcut(
    key: &'static str,
    require_ctrl_or_meta: bool,
    on_match: impl FnMut() + Clone + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_window_shortcut_listener(key, require_ctrl_or_meta, on_match.clone());
        move || drop(guard)
    });
}

/// Traps Tab focus inside the element matching `id` while `active` is `true`.
pub fn use_focus_trap(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard =
            if active.cloned() { dom::FocusTrapGuard::activate(&id.cloned()) } else { None };
        move || drop(guard)
    });
}

/// Fires `on_dismiss` when pointerdown or focusin lands outside the element matching `id`.
pub fn use_outside_dismiss(
    id: impl Readable<Target = String> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = dom::add_outside_dismiss_listener(id.cloned(), on_dismiss.clone());
        move || drop(guard)
    });
}

/// Prevents background wheel/touchmove scrolling outside `id` while `active` is `true`.
pub fn use_outside_scroll_lock(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
) {
    use_effect_with_cleanup(move || {
        let guard = if active.cloned() { dom::add_outside_scroll_lock(id.cloned()) } else { None };
        move || drop(guard)
    });
}

/// Tracks mount state so CSS exit animations finish before unmounting an overlay.
#[derive(Clone, Copy)]
pub struct AnimatedOpen {
    render: Signal<bool>,
    mounted: Signal<Option<Rc<MountedData>>>,
}

impl AnimatedOpen {
    /// Returns `true` while the overlay should remain mounted in the DOM.
    pub fn render(&self) -> bool {
        (self.render)()
    }

    /// Stores the mounted node handle to await CSS exit animations.
    pub fn onmounted(&self, data: Rc<MountedData>) {
        let mut mounted = self.mounted;
        mounted.set(Some(data));
    }
}

/// Defers unmounting until active CSS animations complete after `open` transitions to `false`.
pub fn use_animated_open(open: impl Readable<Target = bool> + Copy + 'static) -> AnimatedOpen {
    let mut show_in_dom = use_signal(|| open.cloned());
    let mut mounted: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut generation = use_hook(|| CopyValue::new(0u64));

    use_effect(move || {
        let current_gen = generation.with_mut(|g| {
            *g = g.wrapping_add(1);
            *g
        });
        if open.cloned() {
            show_in_dom.set(true);
        } else if *show_in_dom.peek() {
            let element = mounted.peek().clone();
            spawn(async move {
                if let Some(el) = element {
                    let _ = el.await_all_animations().await;
                }
                if !open.cloned() && generation() == current_gen {
                    show_in_dom.set(false);
                    mounted.set(None);
                }
            });
        }
    });

    AnimatedOpen { render: show_in_dom, mounted }
}
