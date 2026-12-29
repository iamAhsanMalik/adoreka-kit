//! Platform-gated `<video>` DOM synchronization, fullscreen, picture-in-picture, captions, and
//! metric helpers.

#[cfg(target_arch = "wasm32")]
mod web {
    use dioxus::prelude::{ReadableExt, WritableExt};
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    pub(crate) struct FullscreenListenerGuard {
        target: web_sys::EventTarget,
        closure: Option<Closure<dyn FnMut(web_sys::Event)>>,
    }

    impl Drop for FullscreenListenerGuard {
        fn drop(&mut self) {
            if let Some(closure) = self.closure.take() {
                let _ = self.target.remove_event_listener_with_callback(
                    "fullscreenchange",
                    closure.as_ref().unchecked_ref(),
                );
            }
        }
    }

    pub(crate) struct PipListenerGuard {
        target: web_sys::EventTarget,
        enter_closure: Option<Closure<dyn FnMut(web_sys::Event)>>,
        leave_closure: Option<Closure<dyn FnMut(web_sys::Event)>>,
    }

    impl Drop for PipListenerGuard {
        fn drop(&mut self) {
            if let Some(closure) = self.enter_closure.take() {
                let _ = self.target.remove_event_listener_with_callback(
                    "enterpictureinpicture",
                    closure.as_ref().unchecked_ref(),
                );
            }
            if let Some(closure) = self.leave_closure.take() {
                let _ = self.target.remove_event_listener_with_callback(
                    "leavepictureinpicture",
                    closure.as_ref().unchecked_ref(),
                );
            }
        }
    }

    fn catch_play_rejection(
        res: Result<js_sys::Promise, JsValue>,
        mut playing: dioxus::prelude::Signal<bool>,
    ) {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;

        type PendingEntry =
            (Rc<Cell<bool>>, Closure<dyn FnMut(JsValue)>, Closure<dyn FnMut(JsValue)>);
        thread_local! {
            static PENDING: RefCell<Vec<PendingEntry>> = const { RefCell::new(Vec::new()) };
        }
        let _ = PENDING.with(|cell| {
            cell.try_borrow_mut().map(|mut list| list.retain(|(done, _, _)| !done.get()))
        });
        let mut revert = move || {
            if playing.try_peek().is_ok_and(|p| *p)
                && let Ok(mut slot) = playing.try_write()
            {
                *slot = false;
            }
        };
        let Ok(promise) = res else {
            revert();
            return;
        };
        let done = Rc::new(Cell::new(false));
        let (done_ok, done_err) = (Rc::clone(&done), Rc::clone(&done));
        let on_ok = Closure::<dyn FnMut(JsValue)>::new(move |_| done_ok.set(true));
        let mut on_fail = revert;
        let on_err = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            done_err.set(true);
            on_fail();
        });
        let _ = promise.then2(&on_ok, &on_err);
        PENDING.with(|cell| {
            if let Ok(mut list) = cell.try_borrow_mut() {
                list.push((done, on_ok, on_err));
            }
        });
    }

    fn document() -> Option<web_sys::Document> {
        web_sys::window()?.document()
    }

    fn video_by_id(id: &str) -> Option<web_sys::HtmlVideoElement> {
        document()?.get_element_by_id(id)?.dyn_into().ok()
    }

    fn ignore_promise_rejection(val: JsValue) {
        thread_local! {
            static NOOP_CATCH: Closure<dyn FnMut(JsValue)> = Closure::new(|_| {});
        }
        if let Ok(promise) = val.dyn_into::<js_sys::Promise>() {
            NOOP_CATCH.with(|cb| {
                let _ = promise.catch(cb);
            });
        }
    }

    fn call_no_arg_method(target: &JsValue, name: &str) {
        if let Ok(prop) = js_sys::Reflect::get(target, &JsValue::from_str(name))
            && let Ok(func) = prop.dyn_into::<js_sys::Function>()
            && let Ok(res) = func.call0(target)
        {
            ignore_promise_rejection(res);
        }
    }

    fn matches_doc_element(doc: &web_sys::Document, prop: &str, video: &JsValue) -> bool {
        js_sys::Reflect::get(doc, &JsValue::from_str(prop))
            .is_ok_and(|el| !el.is_null() && !el.is_undefined() && el == *video)
    }

    pub(super) fn is_element_fullscreen(id: &str) -> bool {
        let Some(doc) = document() else {
            return false;
        };
        let Some(video) = video_by_id(id) else {
            return false;
        };
        matches_doc_element(&doc, "fullscreenElement", &JsValue::from(&video))
    }

    pub(crate) fn add_fullscreen_change_listener(
        id: String,
        mut on_change: impl FnMut(bool) + 'static,
    ) -> Option<FullscreenListenerGuard> {
        let target: web_sys::EventTarget = document()?.into();
        let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            on_change(is_element_fullscreen(&id));
        });
        target
            .add_event_listener_with_callback("fullscreenchange", closure.as_ref().unchecked_ref())
            .ok()?;
        Some(FullscreenListenerGuard { target, closure: Some(closure) })
    }

    pub(crate) fn add_pip_change_listeners(
        id: &str,
        on_change: impl FnMut(bool) + 'static,
    ) -> Option<PipListenerGuard> {
        use std::cell::RefCell;
        use std::rc::Rc;

        let target: web_sys::EventTarget = video_by_id(id)?.into();
        let cb: Rc<RefCell<dyn FnMut(bool)>> = Rc::new(RefCell::new(on_change));
        let (cb_enter, cb_leave) = (Rc::clone(&cb), cb);
        let enter_closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            if let Ok(mut f) = cb_enter.try_borrow_mut() {
                f(true);
            }
        });
        let leave_closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            if let Ok(mut f) = cb_leave.try_borrow_mut() {
                f(false);
            }
        });
        target
            .add_event_listener_with_callback(
                "enterpictureinpicture",
                enter_closure.as_ref().unchecked_ref(),
            )
            .ok()?;
        if target
            .add_event_listener_with_callback(
                "leavepictureinpicture",
                leave_closure.as_ref().unchecked_ref(),
            )
            .is_err()
        {
            let _ = target.remove_event_listener_with_callback(
                "enterpictureinpicture",
                enter_closure.as_ref().unchecked_ref(),
            );
            return None;
        }
        Some(PipListenerGuard {
            target,
            enter_closure: Some(enter_closure),
            leave_closure: Some(leave_closure),
        })
    }

    pub(crate) fn sync_video_playback(
        id: &str,
        playing: bool,
        muted: bool,
        volume: f32,
        rate: f64,
        playing_sig: dioxus::prelude::Signal<bool>,
    ) {
        if let Some(video) = video_by_id(id) {
            video.set_muted(muted);
            video.set_volume(f64::from(volume.clamp(0.0, 1.0)));
            video.set_playback_rate(rate.clamp(0.25, 4.0));
            if playing && video.paused() {
                catch_play_rejection(video.play(), playing_sig);
            } else if !playing && !video.paused() {
                let _ = video.pause();
            }
        }
    }

    pub(crate) fn seek_video_element(id: &str, current_time: f64) {
        if current_time.is_finite()
            && let Some(video) = video_by_id(id)
        {
            video.set_current_time(current_time.max(0.0));
        }
    }

    pub(crate) fn sync_fullscreen(id: &str, fullscreen: bool) {
        let (Some(doc), Some(video)) = (document(), video_by_id(id)) else {
            return;
        };
        let video_val = JsValue::from(&video);
        let is_this_fs = matches_doc_element(&doc, "fullscreenElement", &video_val);
        if fullscreen && !is_this_fs {
            call_no_arg_method(&video_val, "requestFullscreen");
        } else if !fullscreen && is_this_fs {
            call_no_arg_method(&JsValue::from(&doc), "exitFullscreen");
        }
    }

    pub(crate) fn sync_pip(id: &str, pip: bool) {
        let (Some(doc), Some(video)) = (document(), video_by_id(id)) else {
            return;
        };
        let video_val = JsValue::from(&video);
        let is_this_pip = matches_doc_element(&doc, "pictureInPictureElement", &video_val);
        if pip && !is_this_pip {
            call_no_arg_method(&video_val, "requestPictureInPicture");
        } else if !pip && is_this_pip {
            call_no_arg_method(&JsValue::from(&doc), "exitPictureInPicture");
        }
    }

    pub(crate) fn sync_subtitles(id: &str, enabled: bool) {
        let Some(video) = video_by_id(id) else {
            return;
        };
        let Ok(tracks) = js_sys::Reflect::get(&video, &JsValue::from_str("textTracks")) else {
            return;
        };
        let len = js_sys::Reflect::get(&tracks, &JsValue::from_str("length"))
            .ok()
            .and_then(|v| v.as_f64())
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map_or(0u32, |v| {
                // v is checked finite and non-negative above; min clamps into u32 range.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    v.min(f64::from(u32::MAX)) as u32
                }
            });
        let mode_key = JsValue::from_str("mode");
        for idx in 0..len {
            if let Ok(track) = js_sys::Reflect::get_u32(&tracks, idx) {
                let mode = if enabled && idx == 0 { "showing" } else { "disabled" };
                let _ = js_sys::Reflect::set(&track, &mode_key, &JsValue::from_str(mode));
            }
        }
    }

    pub(crate) fn read_video_metrics(id: &str) -> Option<(f64, f64)> {
        let video = video_by_id(id)?;
        Some((video.current_time(), video.duration()))
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) use web::{
    FullscreenListenerGuard, PipListenerGuard, add_fullscreen_change_listener,
    add_pip_change_listeners, read_video_metrics, seek_video_element, sync_fullscreen, sync_pip,
    sync_subtitles, sync_video_playback,
};

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct FullscreenListenerGuard;

#[cfg(not(target_arch = "wasm32"))]
impl Drop for FullscreenListenerGuard {
    fn drop(&mut self) {}
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct PipListenerGuard;

#[cfg(not(target_arch = "wasm32"))]
impl Drop for PipListenerGuard {
    fn drop(&mut self) {}
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn add_fullscreen_change_listener(
    _id: String,
    _on_change: impl FnMut(bool) + 'static,
) -> Option<FullscreenListenerGuard> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn add_pip_change_listeners(
    _id: &str,
    _on_change: impl FnMut(bool) + 'static,
) -> Option<PipListenerGuard> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_video_playback(
    _id: &str,
    _playing: bool,
    _muted: bool,
    _volume: f32,
    _rate: f64,
    _playing_sig: dioxus::prelude::Signal<bool>,
) {
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn seek_video_element(_id: &str, _current_time: f64) {}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_fullscreen(_id: &str, _fullscreen: bool) {}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_pip(_id: &str, _pip: bool) {}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_subtitles(_id: &str, _enabled: bool) {}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_video_metrics(_id: &str) -> Option<(f64, f64)> {
    None
}
