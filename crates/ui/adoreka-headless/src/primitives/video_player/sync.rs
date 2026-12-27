//! Platform-gated `<video>` DOM synchronization and metric reader helpers.

#[cfg(target_arch = "wasm32")]
pub(super) fn sync_video_element(
    id: &str,
    playing: bool,
    muted: bool,
    volume: f32,
    rate: f64,
    fullscreen: bool,
    current_time: f64,
) {
    use wasm_bindgen::JsCast;
    if let Some(doc) = web_sys::window().and_then(|w| w.document())
        && let Some(el) = doc.get_element_by_id(id)
        && let Ok(video) = el.dyn_into::<web_sys::HtmlVideoElement>()
    {
        video.set_muted(muted);
        video.set_volume(f64::from(volume.clamp(0.0, 1.0)));
        video.set_playback_rate(rate.clamp(0.25, 4.0));
        if current_time.is_finite() && (video.current_time() - current_time).abs() > 0.5 {
            video.set_current_time(current_time.max(0.0));
        }
        if playing && video.paused() {
            let _ = video.play();
        } else if !playing && !video.paused() {
            let _ = video.pause();
        }
        if fullscreen {
            let _ = video.request_fullscreen();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn sync_video_element(
    _id: &str,
    _playing: bool,
    _muted: bool,
    _volume: f32,
    _rate: f64,
    _fullscreen: bool,
    _current_time: f64,
) {
}

#[cfg(target_arch = "wasm32")]
pub(super) fn read_video_metrics(id: &str) -> Option<(f64, f64)> {
    use wasm_bindgen::JsCast;
    let video = web_sys::window()?
        .document()?
        .get_element_by_id(id)?
        .dyn_into::<web_sys::HtmlVideoElement>()
        .ok()?;
    Some((video.current_time(), video.duration()))
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_video_metrics(_id: &str) -> Option<(f64, f64)> {
    None
}
