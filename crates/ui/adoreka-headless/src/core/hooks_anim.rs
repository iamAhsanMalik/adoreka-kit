//! Exit-animation-aware mount hook and CSS duration parser for [`super::hooks`].

use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{capture_runtime_scope, take_opt};
use crate::core::dom;

/// Tracks mount state so CSS exit animations finish before unmounting an overlay.
#[derive(Clone, Copy)]
pub struct AnimatedOpen {
    render: Memo<bool>,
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
            if !*show.peek() {
                show.set(true);
            }
            return;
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
    let render = use_memo(move || open.cloned() || show());
    AnimatedOpen { render, mounted }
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
