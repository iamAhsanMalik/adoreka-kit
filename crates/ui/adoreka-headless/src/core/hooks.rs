//! Reactive hooks for unique IDs, controlled state, Escape stacks, focus traps, and dismissal.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_vdom::{Runtime, provide_root_context, use_drop};

use crate::core::dom;

#[derive(Clone)]
struct RootIdCounter(Rc<Cell<usize>>);

/// Generates a deterministic per-tree DOM ID prefixed with `"adk-"` (SSR-safe across renders).
pub fn use_unique_id() -> Signal<String> {
    let initial = use_hook(|| {
        let counter = try_consume_context::<RootIdCounter>()
            .unwrap_or_else(|| provide_root_context(RootIdCounter(Rc::new(Cell::new(0)))));
        let id = counter.0.get().saturating_add(1);
        counter.0.set(id);
        format!("adk-{id}")
    });
    use_signal(|| initial)
}

/// Prefers a caller-provided ID when present, syncing `gen_id` so peer ARIA references match.
pub fn use_id_or<T: Clone + PartialEq + 'static>(
    mut gen_id: Signal<T>,
    user_id: ReadSignal<Option<T>>,
) -> Memo<T> {
    let original = use_hook(|| gen_id.peek().clone());
    let original_effect = original.clone();
    use_effect(move || {
        let next = user_id().unwrap_or_else(|| original_effect.clone());
        if *gen_id.peek() != next {
            gen_id.set(next);
        }
    });
    use_drop(move || {
        if let Ok(mut guard) = gen_id.try_write()
            && *guard != original
        {
            *guard = original;
        }
    });
    use_memo(move || user_id().unwrap_or_else(|| gen_id.read().clone()))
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
        let prev = cleanup.try_write().ok().and_then(|mut guard| guard.take());
        if let Some(prev) = prev {
            prev();
        }
    });
}

/// Registers a global LIFO Escape listener participating in the shared dismissal stack.
pub fn use_global_escape_listener(on_escape: impl FnMut() + Clone + 'static) {
    let active = use_signal(|| true);
    use_escape_layer(active, on_escape);
}

#[derive(Clone)]
struct DismissStack(Rc<RefCell<Vec<usize>>>);

fn use_dismiss_stack() -> DismissStack {
    use_hook(|| {
        try_consume_context::<DismissStack>().unwrap_or_else(|| {
            provide_root_context(DismissStack(Rc::new(RefCell::new(Vec::new()))))
        })
    })
}

fn next_layer_id() -> usize {
    static NEXT_LAYER_ID: AtomicUsize = AtomicUsize::new(1);
    NEXT_LAYER_ID.fetch_add(1, Ordering::Relaxed)
}

fn capture_runtime_scope() -> (Option<Rc<Runtime>>, ScopeId) {
    let rt = Runtime::try_current();
    let scope = rt.as_ref().and_then(|r| r.try_current_scope_id()).unwrap_or(ScopeId::ROOT);
    (rt, scope)
}

fn invoke_cloned<F: FnMut() + Clone + 'static>(
    cb_ref: CopyValue<F>,
    rt: Option<&Rc<Runtime>>,
    scope: ScopeId,
) {
    // Clone and release the CopyValue borrow before invoking so re-entrant renders cannot collide.
    let Some(mut handler) = cb_ref.try_peek().ok().map(|g| g.clone()) else {
        return;
    };
    if let Some(runtime) = rt {
        runtime.in_scope(scope, &mut handler);
    } else {
        handler();
    }
}

/// Registers a LIFO Escape dismissal handler active only while this overlay is topmost.
pub fn use_escape_layer(
    active: impl Readable<Target = bool> + Copy + 'static,
    on_escape: impl FnMut() + Clone + 'static,
) {
    let layer_id = use_hook(next_layer_id);
    let stack = use_dismiss_stack();
    let (rt, scope) = use_hook(capture_runtime_scope);
    let mut cb_ref = use_hook(|| CopyValue::new(on_escape.clone()));
    cb_ref.set(on_escape);
    use_effect_with_cleanup(move || {
        let stack_cb = stack.clone();
        let stack_exit = stack.clone();
        let rt_cb = rt.clone();
        let guard = if active.cloned() {
            if let Ok(mut list) = stack.0.try_borrow_mut() {
                list.push(layer_id);
            }
            dom::add_document_keydown_listener("Escape", move || {
                let is_top =
                    stack_cb.0.try_borrow().ok().and_then(|v| v.last().copied()) == Some(layer_id);
                if is_top {
                    invoke_cloned(cb_ref, rt_cb.as_ref(), scope);
                }
            })
        } else {
            None
        };
        move || {
            if let Ok(mut list) = stack_exit.0.try_borrow_mut() {
                list.retain(|&id| id != layer_id);
            }
            drop(guard);
        }
    });
}

/// Registers a document-level `keydown` listener for `key` (zero `document::eval`).
pub fn use_global_keydown_listener(key: &'static str, on_match: impl FnMut() + Clone + 'static) {
    let (rt, scope) = use_hook(capture_runtime_scope);
    let mut cb_ref = use_hook(|| CopyValue::new(on_match.clone()));
    cb_ref.set(on_match);
    use_effect_with_cleanup(move || {
        let rt_cb = rt.clone();
        let guard = dom::add_document_keydown_listener(key, move || {
            invoke_cloned(cb_ref, rt_cb.as_ref(), scope);
        });
        move || drop(guard)
    });
}

/// Registers a window-level keyboard shortcut listener (zero `document::eval`).
pub fn use_global_shortcut(
    key: &'static str,
    require_ctrl_or_meta: bool,
    on_match: impl FnMut() + Clone + 'static,
) {
    let (rt, scope) = use_hook(capture_runtime_scope);
    let mut cb_ref = use_hook(|| CopyValue::new(on_match.clone()));
    cb_ref.set(on_match);
    use_effect_with_cleanup(move || {
        let rt_cb = rt.clone();
        let guard = dom::add_window_shortcut_listener(key, require_ctrl_or_meta, move || {
            invoke_cloned(cb_ref, rt_cb.as_ref(), scope);
        });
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

/// Fires `on_dismiss` when pointerdown or focusin lands outside `id` while `active` is `true`.
pub fn use_outside_dismiss_when(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    let (rt, scope) = use_hook(capture_runtime_scope);
    let mut cb_ref = use_hook(|| CopyValue::new(on_dismiss.clone()));
    cb_ref.set(on_dismiss);
    use_effect_with_cleanup(move || {
        let rt_cb = rt.clone();
        let guard = if active.cloned() {
            dom::add_outside_dismiss_listener(id.cloned(), move || {
                invoke_cloned(cb_ref, rt_cb.as_ref(), scope);
            })
        } else {
            None
        };
        move || drop(guard)
    });
}

/// Fires `on_dismiss` unconditionally when pointerdown or focusin lands outside `id`.
pub fn use_outside_dismiss(
    id: impl Readable<Target = String> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    let active = use_signal(|| true);
    use_outside_dismiss_when(id, active, on_dismiss);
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

/// Defers unmounting until exit completes after `open` transitions to `false`.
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
            // Avoids unreleased `MountedData::await_all_animations` so external crates.io
            // `dioxus = "=0.8.0-alpha.4"` consumers compile without `[patch.crates-io]`.
            spawn(async move {
                if !open.cloned() && generation() == current_gen {
                    show_in_dom.set(false);
                    mounted.set(None);
                }
            });
        }
    });

    AnimatedOpen { render: show_in_dom, mounted }
}
