//! Toast queue context handle with eviction and pause/resume auto-dismiss timers.

use std::collections::HashMap;

use dioxus::prelude::*;

use super::types::{ToastEntry, ToastOptions, ToastType, ToastUpdate};
use crate::core::dom::{self, TimeoutGuard};

fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

pub(super) struct TimerState {
    guard: Option<TimeoutGuard>,
    started_at_ms: f64,
    remaining_ms: u32,
    paused: bool,
}

/// Reactive handle for pushing, updating, pausing, and dismissing toast notifications.
#[derive(Clone, Copy)]
pub struct Toasts {
    pub(super) items: Signal<Vec<ToastEntry>>,
    pub(super) next_id: Signal<usize>,
    pub(super) max_items: Signal<usize>,
    pub(super) timers: CopyValue<HashMap<usize, TimerState>>,
}

impl Toasts {
    fn schedule_entry_timer(self, id: usize, ms: u32) {
        let mut items = self.items;
        let mut timers = self.timers;
        let started_at_ms = now_ms();
        let guard = dom::schedule_timeout(ms, move || {
            if let Ok(mut map) = timers.try_write() {
                map.remove(&id);
            }
            if let Ok(mut list) = items.try_write() {
                list.retain(|t| t.id != id);
            }
        });
        if let Ok(mut map) = timers.try_write() {
            map.retain(|_, st| st.guard.as_ref().is_none_or(|g| !g.is_fired()));
            map.insert(id, TimerState { guard, started_at_ms, remaining_ms: ms, paused: false });
        }
    }

    fn evict_overflow(&mut self) {
        let limit = *self.max_items.peek();
        if limit == 0 {
            return;
        }
        loop {
            let evict_id = {
                let list = self.items.read();
                if list.len() <= limit {
                    None
                } else {
                    list.iter().find(|t| !t.permanent).map(|t| t.id)
                }
            };
            let Some(id) = evict_id else { break };
            if let Ok(mut map) = self.timers.try_write() {
                map.remove(&id);
            }
            self.items.write().retain(|t| t.id != id);
        }
    }

    /// Enqueues a new toast, evicting the oldest non-permanent toast when `max_toasts` is
    /// exceeded, and returns its unique identifier.
    pub fn show(&mut self, title: String, toast_type: ToastType, options: ToastOptions) -> usize {
        let id = *self.next_id.read();
        self.next_id.set(id + 1);
        let duration = options.duration;
        let permanent = options.permanent;
        self.items.write().push(ToastEntry {
            id,
            title,
            description: options.description,
            toast_type,
            variant: options.variant,
            duration,
            permanent,
            dismissible: options.dismissible,
        });
        self.evict_overflow();
        let still_present = self.items.peek().iter().any(|t| t.id == id);
        if still_present
            && !permanent
            && let Some(dur) = duration
            && let Ok(ms) = u32::try_from(dur.as_millis())
            && ms > 0
        {
            self.schedule_entry_timer(id, ms);
        }
        id
    }

    /// Pauses the pending auto-dismiss timer for toast `id`, preserving remaining time.
    pub fn pause(&mut self, id: usize) {
        let now = now_ms();
        if let Ok(mut map) = self.timers.try_write()
            && let Some(st) = map.get_mut(&id)
            && !st.paused
        {
            st.guard = None;
            let elapsed = (now - st.started_at_ms).max(0.0);
            let elapsed_ms = if elapsed >= f64::from(u32::MAX) { u32::MAX } else { elapsed as u32 };
            st.remaining_ms = st.remaining_ms.saturating_sub(elapsed_ms);
            st.paused = true;
        }
    }

    /// Resumes a previously paused auto-dismiss timer for toast `id`.
    pub fn resume(&mut self, id: usize) {
        let resume_ms = {
            let Ok(mut map) = self.timers.try_write() else { return };
            let Some(st) = map.get_mut(&id) else { return };
            if !st.paused {
                return;
            }
            st.paused = false;
            st.remaining_ms
        };
        if resume_ms > 0 {
            self.schedule_entry_timer(id, resume_ms);
        } else {
            self.dismiss(id);
        }
    }

    /// Returns the reactive list signal of currently queued toast entries.
    pub fn items(&self) -> Signal<Vec<ToastEntry>> {
        self.items
    }

    /// Applies a partial [`ToastUpdate`] to an existing toast by `id`.
    pub fn update(&mut self, id: usize, patch: ToastUpdate) {
        if let Some(entry) = self.items.write().iter_mut().find(|t| t.id == id) {
            if let Some(title) = patch.title {
                entry.title = title;
            }
            if let Some(desc) = patch.description {
                entry.description = Some(desc);
            }
            if let Some(kind) = patch.toast_type {
                entry.toast_type = kind;
            }
            if let Some(variant) = patch.variant {
                entry.variant = variant;
            }
        }
    }

    /// Removes the toast matching `id` and cancels its pending auto-dismiss timer.
    pub fn dismiss(&mut self, id: usize) {
        if let Ok(mut map) = self.timers.try_write() {
            map.remove(&id);
        }
        self.items.write().retain(|t| t.id != id);
    }

    /// Clears all queued toasts and cancels all pending timers.
    pub fn dismiss_all(&mut self) {
        if let Ok(mut map) = self.timers.try_write() {
            map.clear();
        }
        self.items.write().clear();
    }

    /// Returns the number of currently active toasts.
    pub fn len(&self) -> usize {
        self.items.read().len()
    }

    /// Returns `true` when zero toasts are queued.
    pub fn is_empty(&self) -> bool {
        self.items.read().is_empty()
    }

    /// Enqueues a success toast.
    pub fn success(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Success, options)
    }

    /// Enqueues an error toast.
    pub fn error(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Error, options)
    }

    /// Enqueues a warning toast.
    pub fn warning(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Warning, options)
    }

    /// Enqueues an informational toast.
    pub fn info(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Info, options)
    }

    /// Enqueues a loading toast.
    pub fn loading(&mut self, title: String, options: ToastOptions) -> usize {
        self.show(title, ToastType::Loading, options)
    }
}

/// Returns the enclosing [`Toasts`] queue handle from context.
pub fn use_toast() -> Toasts {
    use_context::<Toasts>()
}
