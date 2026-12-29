//! Zero-cost non-WASM no-op stubs matching `dom_web.rs` signatures (zero `document::eval`).

#[cfg(any(feature = "core", feature = "media"))]
use super::ImageLoadStatus;

pub(crate) struct EventListenerGuard;
impl Drop for EventListenerGuard {
    fn drop(&mut self) {}
}

pub(crate) struct ListenerGroup;
impl Drop for ListenerGroup {
    fn drop(&mut self) {}
}

pub(crate) struct FocusTrapGuard;
impl FocusTrapGuard {
    pub(crate) fn activate(_container_id: &str) -> Option<Self> {
        None
    }
}
impl Drop for FocusTrapGuard {
    fn drop(&mut self) {}
}

pub(crate) fn add_document_keydown_listener(
    _target_key: &'static str,
    _on_match: impl FnMut() + 'static,
) -> Option<EventListenerGuard> {
    None
}

pub(crate) fn add_window_shortcut_listener(
    _target_key: &'static str,
    _require_ctrl_or_meta: bool,
    _on_match: impl FnMut() + 'static,
) -> Option<EventListenerGuard> {
    None
}

pub(crate) fn add_outside_dismiss_listener(
    _root_id: String,
    _on_dismiss: impl FnMut() + 'static,
) -> Option<ListenerGroup> {
    None
}

pub(crate) fn add_outside_scroll_lock(_root_id: &str) -> Option<ListenerGroup> {
    None
}

#[cfg(feature = "core")]
pub(crate) fn sync_checkbox_input(_id: &str, _checked: bool, _indeterminate: bool) {}

#[cfg(any(feature = "core", feature = "media"))]
pub(crate) fn check_image_complete(_id: &str, _expected_src: &str) -> ImageLoadStatus {
    ImageLoadStatus::Unsupported
}

#[cfg(feature = "core")]
pub(crate) fn add_document_drag_drop_listener(
    _on_drop: impl FnMut() + 'static,
    _on_end: impl FnMut() + 'static,
) -> Option<ListenerGroup> {
    None
}

// Shared DOM pointer-capture helper wired by pointer-drag primitives in sibling PR #60 groups.
#[allow(dead_code)]
pub(crate) fn set_pointer_capture(_el_id: &str, _pointer_id: i32) {}

// Shared DOM pointer-capture helper wired by pointer-drag primitives in sibling PR #60 groups.
#[allow(dead_code)]
pub(crate) fn release_pointer_capture(_el_id: &str, _pointer_id: i32) {}

pub(crate) fn focus_element_by_id(_id: &str) {}

#[cfg(any(feature = "core", feature = "media", feature = "enterprise"))]
pub(crate) fn get_element_rect(_id: &str) -> Option<(f64, f64, f64, f64)> {
    None
}

#[cfg(feature = "core")]
pub(crate) fn get_scroll_top(_id: &str) -> Option<f64> {
    None
}

#[cfg(any(feature = "core", feature = "data", feature = "enterprise"))]
pub(crate) struct TimeoutGuard(
    #[expect(dead_code, reason = "keeps stub non-ZST to match wasm32 TimeoutGuard handle")] i32,
);
#[cfg(feature = "core")]
impl TimeoutGuard {
    // Signature mirrors wasm32 TimeoutGuard::is_fired(&self) on non-WASM stubs.
    #[allow(clippy::unused_self)]
    pub(crate) const fn is_fired(&self) -> bool {
        false
    }
}
#[cfg(any(feature = "core", feature = "data", feature = "enterprise"))]
impl Drop for TimeoutGuard {
    fn drop(&mut self) {}
}

#[cfg(any(feature = "core", feature = "data", feature = "enterprise"))]
pub(crate) fn schedule_timeout(
    _ms: u32,
    _on_fire: impl FnOnce() + 'static,
) -> Option<TimeoutGuard> {
    None
}

pub(crate) struct ExitAnimationGuard;
impl Drop for ExitAnimationGuard {
    fn drop(&mut self) {}
}

pub(crate) fn await_element_exit_animation<T>(
    _el: &T,
    _on_done: impl FnOnce() + 'static,
) -> Option<ExitAnimationGuard> {
    None
}
