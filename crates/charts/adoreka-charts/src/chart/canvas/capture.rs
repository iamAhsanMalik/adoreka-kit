//! Pointer capture helpers and pan/wheel zoom math for `chart::Canvas`.

use dioxus::prelude::ReadableExt;

use crate::chart::context::ChartContext;

pub(super) fn surface_dom_id(ctx: &ChartContext) -> String {
    let sid = ctx.surface_id.peek();
    if ctx.active_renderer() == "canvas" {
        format!("dx-chart-canvas-{sid}")
    } else {
        format!("dx-chart-svg-{sid}")
    }
}

pub(super) fn set_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map")))]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.set_pointer_capture(pointer_id);
    }
    #[cfg(not(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map"))))]
    let _ = (id, pointer_id);
}

pub(super) fn release_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map")))]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.release_pointer_capture(pointer_id);
    }
    #[cfg(not(all(target_arch = "wasm32", any(feature = "canvas", feature = "world-map"))))]
    let _ = (id, pointer_id);
}

/// Converts a Shift+drag viewBox delta into raw bucket pan delta without clamping
/// `px_per_bucket` to `>= 1.0`, so zoomed multi-thousand-point charts track 1:1.
#[inline]
pub(super) fn compute_pan_delta(dx_vx: f64, plot_w: f64, span: usize) -> isize {
    if !dx_vx.is_finite() || !plot_w.is_finite() || plot_w <= 0.0 {
        return 0;
    }
    let span_f = span.max(1) as f64;
    let px_per_bucket = (plot_w / span_f).max(1e-6);
    -(dx_vx / px_per_bucket).round() as isize
}

/// Maps a wheel delta in CSS pixels to a smooth exponential zoom factor
/// (`< 1.0` zooms in, `> 1.0` zooms out).
#[inline]
pub(super) fn wheel_zoom_factor(dy_px: f64) -> f64 {
    (dy_px.clamp(-300.0, 300.0) * 0.0022).exp().clamp(0.5, 2.0)
}

#[cfg(test)]
mod tests {
    use super::{compute_pan_delta, wheel_zoom_factor};

    #[test]
    fn pan_delta_tracks_zoomed_high_density_series_accurately() {
        // 2000 buckets across 500px => 0.25 px/bucket; dragging left 50px pans +200 buckets.
        assert_eq!(compute_pan_delta(-50.0, 500.0, 2000), 200);
        assert_eq!(compute_pan_delta(25.0, 500.0, 2000), -100);
        assert_eq!(compute_pan_delta(10.0, 0.0, 100), 0);
        assert_eq!(compute_pan_delta(f64::NAN, 500.0, 100), 0);
    }

    #[test]
    fn wheel_zoom_factor_scales_with_delta_magnitude() {
        let gentle_in = wheel_zoom_factor(-10.0);
        let notch_in = wheel_zoom_factor(-100.0);
        let notch_out = wheel_zoom_factor(100.0);
        assert!(notch_in < gentle_in && gentle_in < 1.0);
        assert!(notch_out > 1.0);
        assert!((wheel_zoom_factor(-1000.0) - 0.516_85).abs() < 0.01);
        assert!((wheel_zoom_factor(1000.0) - 1.934_79).abs() < 0.01);
    }
}
