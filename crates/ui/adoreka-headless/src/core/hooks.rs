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

fn take_opt<T: 'static>(mut slot: CopyValue<Option<T>>) -> Option<T> {
    slot.try_write().ok()?.take()
}

/// Prefers a caller-provided ID when present, syncing `gen_id` so peer ARIA references match.
pub fn use_id_or<T: Clone + PartialEq + 'static>(
    mut gen_id: Signal<T>,
    user_id: ReadSignal<Option<T>>,
) -> Memo<T> {
    let original = use_hook(|| gen_id.peek().clone());
    let orig_fx = original.clone();
    use_effect(move || {
        let next = user_id().unwrap_or_else(|| orig_fx.clone());
        if *gen_id.peek() != next {
            gen_id.set(next);
        }
    });
    use_drop(move || {
        if let Ok(mut g) = gen_id.try_write()
            && *g != original
        {
            *g = original;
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
pub fn use_effect_with_cleanup<F: FnMut() -> C + 'static, C: FnOnce() + 'static>(mut effect: F) {
    let mut cleanup = use_hook(|| CopyValue::new(None::<C>));
    use_effect(move || {
        if let Some(prev) = cleanup.take() {
            prev();
        }
        cleanup.set(Some(effect()));
    });
    use_drop(move || {
        if let Some(prev) = take_opt(cleanup) {
            prev();
        }
    });
}

/// Registers a global LIFO Escape listener participating in the shared dismissal stack.
pub fn use_global_escape_listener(on_escape: impl FnMut() + Clone + 'static) {
    use_escape_layer(use_signal(|| true), on_escape);
}

#[derive(Clone)]
struct DismissStack(Rc<RefCell<Vec<usize>>>);

fn use_dismiss_stack() -> DismissStack {
    use_hook(|| {
        try_consume_context::<DismissStack>()
            .unwrap_or_else(|| provide_root_context(DismissStack(Rc::default())))
    })
}

fn next_layer_id() -> usize {
    static NEXT: AtomicUsize = AtomicUsize::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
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
    let Some(mut f) = cb_ref.try_peek().ok().map(|g| g.clone()) else { return };
    if let Some(runtime) = rt {
        runtime.in_scope(scope, &mut f);
    } else {
        f();
    }
}

fn use_dom_listener<F: FnMut() + Clone + 'static, G: 'static>(
    cb: F,
    mut attach: impl FnMut(CopyValue<F>, Option<Rc<Runtime>>, ScopeId) -> G + 'static,
) {
    let (rt, scope) = use_hook(capture_runtime_scope);
    let mut cb_ref = use_hook(|| CopyValue::new(cb.clone()));
    cb_ref.set(cb);
    use_effect_with_cleanup(move || {
        let g = attach(cb_ref, rt.clone(), scope);
        move || drop(g)
    });
}

/// Registers a LIFO Escape dismissal handler active only while this overlay is topmost.
pub fn use_escape_layer(
    active: impl Readable<Target = bool> + Copy + 'static,
    on_escape: impl FnMut() + Clone + 'static,
) {
    let (layer_id, stack) = (use_hook(next_layer_id), use_dismiss_stack());
    use_dom_listener(on_escape, move |cb_ref, rt, scope| {
        let (stack_cb, stack_exit) = (stack.clone(), stack.clone());
        let g = active.cloned().then(|| {
            if let Ok(mut list) = stack.0.try_borrow_mut() {
                list.push(layer_id);
            }
            dom::add_document_keydown_listener("Escape", move || {
                if stack_cb.0.try_borrow().ok().and_then(|v| v.last().copied()) == Some(layer_id) {
                    invoke_cloned(cb_ref, rt.as_ref(), scope);
                }
            })
        });
        move || {
            if let Ok(mut list) = stack_exit.0.try_borrow_mut() {
                list.retain(|&id| id != layer_id);
            }
            drop(g);
        }
    });
}

/// Registers a document-level `keydown` listener for `key` (zero `document::eval`).
pub fn use_global_keydown_listener(key: &'static str, on_match: impl FnMut() + Clone + 'static) {
    use_dom_listener(on_match, move |cb, rt, scope| {
        dom::add_document_keydown_listener(key, move || invoke_cloned(cb, rt.as_ref(), scope))
    });
}

/// Registers a window-level keyboard shortcut listener (zero `document::eval`).
pub fn use_global_shortcut(
    key: &'static str,
    ctrl_or_meta: bool,
    on_match: impl FnMut() + Clone + 'static,
) {
    use_dom_listener(on_match, move |cb, rt, scope| {
        dom::add_window_shortcut_listener(key, ctrl_or_meta, move || {
            invoke_cloned(cb, rt.as_ref(), scope);
        })
    });
}

/// Traps Tab focus inside the element matching `id` while `active` is `true`.
pub fn use_focus_trap(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
) {
    use_effect_with_cleanup(move || {
        let g = active.cloned().then(|| dom::FocusTrapGuard::activate(&id.cloned()));
        move || drop(g)
    });
}

/// Fires `on_dismiss` when pointerdown or focusin lands outside `id` while `active` is `true`.
pub fn use_outside_dismiss_when(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    use_dom_listener(on_dismiss, move |cb, rt, scope| {
        active.cloned().then(|| {
            dom::add_outside_dismiss_listener(id.cloned(), move || {
                invoke_cloned(cb, rt.as_ref(), scope);
            })
        })
    });
}

/// Fires `on_dismiss` unconditionally when pointerdown or focusin lands outside `id`.
pub fn use_outside_dismiss(
    id: impl Readable<Target = String> + Copy + 'static,
    on_dismiss: impl FnMut() + Clone + 'static,
) {
    use_outside_dismiss_when(id, use_signal(|| true), on_dismiss);
}

/// Prevents background wheel/touchmove scrolling outside `id` while `active` is `true`.
pub fn use_outside_scroll_lock(
    id: impl Readable<Target = String> + Copy + 'static,
    active: impl Readable<Target = bool> + Copy + 'static,
) {
    use_effect_with_cleanup(move || {
        let g = active.cloned().then(|| dom::add_outside_scroll_lock(&id.cloned()));
        move || drop(g)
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

/// Parses CSS animation/transition duration and delay lists into the max wait in milliseconds.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn parse_max_css_duration_ms(dur: &str, delay: &str) -> u32 {
    let parse_ms = |tok: &str| {
        let t = tok.trim().to_ascii_lowercase();
        let (n, s) = t
            .strip_suffix("ms")
            .map_or_else(|| t.strip_suffix('s').map_or(("", 0.0), |v| (v, 1e3)), |v| (v, 1.0));
        n.trim().parse::<f64>().ok().filter(|v| v.is_finite()).map_or(0.0, |v| v * s)
    };
    let delays: Vec<f64> = delay.split(',').map(parse_ms).collect();
    let max_ms = dur.split(',').enumerate().fold(0.0_f64, |acc, (i, part)| {
        let (d, dl) = (parse_ms(part), delays.get(i % delays.len().max(1)).copied().unwrap_or(0.0));
        if d > 0.0 { acc.max((d + dl).max(0.0)) } else { acc }
    });
    if !max_ms.is_finite() || max_ms <= 0.0 {
        return 0;
    }
    // max_ms is finite and strictly positive; min clamps it into u32 range.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        max_ms.ceil().min(f64::from(u32::MAX)) as u32
    }
}

/// Defers unmounting until CSS exit animations complete after `open` transitions to `false`.
pub fn use_animated_open(open: impl Readable<Target = bool> + Copy + 'static) -> AnimatedOpen {
    let mut show = use_signal(|| open.cloned());
    let mut mounted: Signal<Option<Rc<MountedData>>> = use_signal(|| None);
    let mut generation = use_hook(|| CopyValue::new(0u64));
    let mut exit_guard = use_hook(|| CopyValue::new(None::<dom::ExitAnimationGuard>));
    let (rt, scope) = use_hook(capture_runtime_scope);
    use_drop(move || drop(take_opt(exit_guard)));
    use_effect(move || {
        let cur_gen = generation.with_mut(|g| (*g = g.wrapping_add(1), *g).1);
        if open.cloned() {
            exit_guard.set(None);
            return show.set(true);
        }
        if !*show.peek() {
            return;
        }
        let rt_cb = rt.clone();
        let mut close = move || {
            if !*open.peek() && *generation.peek() == cur_gen {
                show.set(false);
                mounted.set(None);
            }
        };
        let on_done = move || {
            let mut run = move || {
                close();
                spawn(async move {
                    if *generation.peek() == cur_gen {
                        drop(take_opt(exit_guard));
                    }
                });
            };
            if let Some(r) = rt_cb.as_ref() { r.in_scope(scope, run) } else { run() }
        };
        let m_ref = mounted.peek();
        #[cfg(target_arch = "wasm32")]
        let guard = m_ref.as_ref().and_then(|m| {
            dom::await_element_exit_animation(m.downcast::<web_sys::Element>()?, on_done)
        });
        #[cfg(not(target_arch = "wasm32"))]
        let guard = m_ref.as_ref().and_then(|m| dom::await_element_exit_animation(m, on_done));
        drop(m_ref);
        let wait = guard.is_some();
        exit_guard.set(guard);
        if !wait {
            spawn(async move { close() });
        }
    });
    AnimatedOpen { render: show, mounted }
}

#[cfg(test)]
mod tests {
    use super::parse_max_css_duration_ms as p;

    #[test]
    fn parse_css_durations_and_delays() {
        assert_eq!((p("0s", "0s"), p("150ms", "0s"), p("0.2s, 350ms", "0s")), (0, 150, 350));
        assert_eq!((p("0.1s", "50ms"), p("invalid", "50ms"), p("0.2s", "-50ms")), (150, 0, 150));
        assert_eq!((p("0.1s", "-200ms"), p("0s", "500ms"), p("0.2s, 0.1s", "50ms")), (0, 0, 250));
    }
}
