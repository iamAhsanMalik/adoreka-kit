//! Pointer capture helpers and zoom-aware pan / cursor-centered wheel math for `world_map::Canvas`.

use adoreka_charts_core::world_map::{MapCamera, MapProjection, unproject_point};
use dioxus::prelude::ReadableExt;

use super::super::context::{WorldMapContext, clamp_lat, clamp_zoom, wrap_lon};

pub(super) fn surface_dom_id(ctx: &WorldMapContext) -> String {
    let sid = ctx.surface_id.peek();
    if ctx.active_renderer() == "canvas" {
        format!("dx-map-canvas-{sid}")
    } else {
        format!("dx-map-svg-{sid}")
    }
}

pub(super) fn set_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.set_pointer_capture(pointer_id);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

pub(super) fn release_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.release_pointer_capture(pointer_id);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

/// Maps a wheel delta in CSS pixels to a smooth exponential zoom factor
/// (`> 1.0` zooms in on scroll-up, `< 1.0` zooms out on scroll-down).
#[inline]
pub(super) fn wheel_zoom_factor(dy_px: f64) -> f64 {
    if !dy_px.is_finite() {
        return 1.0;
    }
    (-dy_px.clamp(-300.0, 300.0) * 0.0022).exp().clamp(0.5, 2.0)
}

/// Computes drag longitude/latitude delta scaled by zoom level and viewport size so panning
/// tracks the cursor cleanly at any zoom factor.
pub(super) fn compute_drag_camera_delta(
    dx_px: f64,
    dy_px: f64,
    start_lat: f64,
    zoom: f64,
    projection: MapProjection,
    scene_w: f64,
    scene_h: f64,
    rect: Option<(f64, f64, f64, f64)>,
) -> (f64, f64) {
    let (vx_dx, vx_dy) = match rect {
        Some((_, _, rw, rh)) if rw.is_finite() && rh.is_finite() && rw > 1.0 && rh > 1.0 => {
            (dx_px * (scene_w / rw), dy_px * (scene_h / rh))
        }
        _ => (dx_px, dy_px),
    };
    let z = clamp_zoom(if zoom.is_finite() { zoom } else { 1.0 });
    if projection == MapProjection::Globe {
        let r = (scene_w.min(scene_h) * 0.44 * z).max(1.0);
        let deg_per_px = (1.0 / r).to_degrees();
        let cos_lat = start_lat.to_radians().cos().abs().max(0.35);
        (-vx_dx * deg_per_px / cos_lat, vx_dy * deg_per_px)
    } else {
        let scale = ((scene_w / 360.0).min(scene_h / 180.0) * z).max(1e-4);
        (-vx_dx / scale, vx_dy / scale)
    }
}

/// Computes the camera after zooming by `factor` anchored around viewBox point `(vx, vy)`.
pub(super) fn compute_cursor_zoom_camera(
    old_cam: MapCamera,
    factor: f64,
    vx: f64,
    vy: f64,
    projection: MapProjection,
    scene_w: f64,
    scene_h: f64,
) -> MapCamera {
    let cur_zoom = if old_cam.zoom.is_finite() { old_cam.zoom } else { 1.0 };
    let next_zoom = clamp_zoom(cur_zoom * factor);
    if (next_zoom - cur_zoom).abs() <= 1e-6 {
        return MapCamera { zoom: next_zoom, ..old_cam };
    }
    let anchor = unproject_point(vx, vy, projection, old_cam, scene_w, scene_h);
    let mut cam = MapCamera { lon: old_cam.lon, lat: old_cam.lat, zoom: next_zoom };
    if let Some((a_lon, a_lat)) = anchor {
        for _ in 0..2 {
            if let Some((after_lon, after_lat)) =
                unproject_point(vx, vy, projection, cam, scene_w, scene_h)
            {
                cam.lon = wrap_lon(cam.lon + (a_lon - after_lon));
                cam.lat = clamp_lat(cam.lat + (a_lat - after_lat));
            } else {
                break;
            }
        }
    }
    cam
}

#[cfg(test)]
mod tests {
    use adoreka_charts_core::world_map::{MapCamera, MapProjection, project_point};

    use super::{compute_cursor_zoom_camera, compute_drag_camera_delta, wheel_zoom_factor};

    #[test]
    fn wheel_zoom_factor_scales_with_delta_magnitude() {
        let gentle_in = wheel_zoom_factor(-10.0);
        let notch_in = wheel_zoom_factor(-120.0);
        let notch_out = wheel_zoom_factor(120.0);
        assert!(notch_in > gentle_in && gentle_in > 1.0);
        assert!(notch_out < 1.0);
        assert!((wheel_zoom_factor(f64::NAN) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn drag_delta_scales_inversely_with_zoom() {
        let (dlon_1, dlat_1) = compute_drag_camera_delta(
            40.0,
            20.0,
            0.0,
            1.0,
            MapProjection::Flat,
            880.0,
            410.0,
            None,
        );
        let (dlon_4, dlat_4) = compute_drag_camera_delta(
            40.0,
            20.0,
            0.0,
            4.0,
            MapProjection::Flat,
            880.0,
            410.0,
            None,
        );
        assert!((dlon_1 / dlon_4 - 4.0).abs() < 1e-6);
        assert!((dlat_1 / dlat_4 - 4.0).abs() < 1e-6);
    }

    #[test]
    fn cursor_zoom_keeps_flat_anchor_point_under_cursor() {
        let old = MapCamera { lon: 10.0, lat: 15.0, zoom: 1.0 };
        let vx = 620.0;
        let vy = 130.0;
        let next = compute_cursor_zoom_camera(old, 1.8, vx, vy, MapProjection::Flat, 880.0, 410.0);
        let anchor_lon = 10.0 + (vx - 440.0) / (410.0 / 180.0);
        let anchor_lat = 15.0 - (vy - 205.0) / (410.0 / 180.0);
        let after = project_point(anchor_lon, anchor_lat, MapProjection::Flat, next, 880.0, 410.0);
        assert!((after.x - vx).abs() < 1e-4);
        assert!((after.y - vy).abs() < 1e-4);
    }
}
