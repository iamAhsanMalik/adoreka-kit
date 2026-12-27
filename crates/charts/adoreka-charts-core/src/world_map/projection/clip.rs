//! Polygon ring clipping and SVG path emission for orthographic 3D Globe
//! (via `globe_clip`) and equirectangular Flat maps (Sutherland–Hodgman antimeridian ring
//! splitting).

use crate::math::push_f64_1;
use crate::world_map::geodesy::wrap_dlon;

use super::globe_clip::{GlobeVert, append_globe_ring};
use super::{MapCamera, MapProjection, ProjectionFrame, camera_valid};

/// Reusable scratch buffers for zero-churn ring clipping across all 177 countries per frame.
pub(crate) struct RingScratch {
    flat_raw: Vec<(f64, f64)>,
    flat_a: Vec<(f64, f64)>,
    flat_b: Vec<(f64, f64)>,
    pub(super) globe_verts: Vec<GlobeVert>,
}

impl RingScratch {
    pub(crate) fn with_capacity(cap: usize) -> Self {
        Self {
            flat_raw: Vec::with_capacity(cap),
            flat_a: Vec::with_capacity(cap),
            flat_b: Vec::with_capacity(cap),
            globe_verts: Vec::with_capacity(cap),
        }
    }
}

#[inline]
pub(super) fn push_cmd_1(d: &mut String, cmd: u8, x: f64, y: f64) {
    d.push(cmd as char);
    push_f64_1(d, x);
    d.push(' ');
    push_f64_1(d, y);
    d.push(' ');
}

/// Sutherland–Hodgman clip against vertical half-plane `u >= bound` (`keep_ge = true`)
/// or `u <= bound` (`keep_ge = false`).
#[inline]
fn clip_poly_u(input: &[(f64, f64)], bound: f64, keep_ge: bool, output: &mut Vec<(f64, f64)>) {
    output.clear();
    let n = input.len();
    if n < 3 {
        return;
    }
    let inside = |u: f64| if keep_ge { u >= bound } else { u <= bound };
    let mut prev = input[n - 1];
    let mut prev_in = inside(prev.0);
    for &cur in input {
        let cur_in = inside(cur.0);
        if cur_in != prev_in {
            let denom = cur.0 - prev.0;
            let t =
                if denom.abs() > 1e-12 { ((bound - prev.0) / denom).clamp(0.0, 1.0) } else { 0.5 };
            output.push((bound, prev.1 + t * (cur.1 - prev.1)));
        }
        if cur_in {
            output.push(cur);
        }
        prev = cur;
        prev_in = cur_in;
    }
}

// Internal geometry/rendering helper taking explicit coordinate and layout parameters.
#[allow(clippy::too_many_arguments)]
pub(super) fn append_flat_ring(
    d: &mut String,
    ring: &[(f32, f32)],
    cam: MapCamera,
    cam_lat: f64,
    zoom: f64,
    width: f64,
    height: f64,
    scratch: &mut RingScratch,
) {
    let slice = if ring.len() > 1 && ring[0] == ring[ring.len() - 1] {
        &ring[..ring.len() - 1]
    } else {
        ring
    };
    if slice.len() < 3 || !slice.iter().all(|&(lo, la)| lo.is_finite() && la.is_finite()) {
        return;
    }

    let cam_lon = wrap_dlon(cam.lon);
    let scale = (width / 360.0).min(height / 180.0) * zoom;
    let cx = width * 0.5;
    let cy = height * 0.5;

    // Fast path: check whether any edge crosses the ±180° seam relative to `cam_lon`.
    let mut crosses_seam = false;
    let mut prev_d = wrap_dlon(f64::from(slice[slice.len() - 1].0) - cam_lon);
    for &(lon, _) in slice {
        let cur_d = wrap_dlon(f64::from(lon) - cam_lon);
        if (cur_d - prev_d).abs() > 180.0 {
            crosses_seam = true;
            break;
        }
        prev_d = cur_d;
    }

    if !crosses_seam {
        for (i, &(lon, lat)) in slice.iter().enumerate() {
            let dlon = wrap_dlon(f64::from(lon) - cam_lon);
            let x = cx + dlon * scale;
            let y = cy - (f64::from(lat) - cam_lat) * scale;
            push_cmd_1(d, if i == 0 { b'M' } else { b'L' }, x, y);
        }
        d.push_str("Z ");
        return;
    }

    // Split path: unwrap into continuous longitude coordinates around `cam_lon`.
    scratch.flat_raw.clear();
    let mut prev_dlon = wrap_dlon(f64::from(slice[0].0) - cam_lon);
    let u0 = prev_dlon;
    let mut u = u0;
    scratch.flat_raw.push((u, f64::from(slice[0].1)));
    for &(lon, lat) in &slice[1..] {
        let next_dlon = wrap_dlon(f64::from(lon) - cam_lon);
        u += wrap_dlon(next_dlon - prev_dlon);
        prev_dlon = next_dlon;
        scratch.flat_raw.push((u, f64::from(lat)));
    }

    // Pole-spanning rings (e.g. Antarctica closed along lat = -90°) don't return to `u0`
    // under step-by-step unwrapping; shift the raw WGS84 ring directly by `-cam_lon`.
    let close_step = wrap_dlon(u0 - prev_dlon);
    if (u + close_step - u0).abs() > 180.0 {
        scratch.flat_raw.clear();
        for &(lon, lat) in slice {
            scratch.flat_raw.push((f64::from(lon) - cam_lon, f64::from(lat)));
        }
    }

    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    for &(ux, _) in &scratch.flat_raw {
        if ux < u_min {
            u_min = ux;
        }
        if ux > u_max {
            u_max = ux;
        }
    }
    if !u_min.is_finite() || !u_max.is_finite() {
        return;
    }

    let k_min = ((u_min + 180.0) / 360.0).floor() as i32;
    let k_max =
        (((u_max + 180.0) / 360.0).ceil() as i32).saturating_sub(1).min(k_min.saturating_add(4));

    for k in k_min..=k_max {
        let shift = 360.0 * f64::from(k);
        let left = -180.0 + shift;
        let right = 180.0 + shift;
        clip_poly_u(&scratch.flat_raw, left, true, &mut scratch.flat_a);
        clip_poly_u(&scratch.flat_a, right, false, &mut scratch.flat_b);
        if scratch.flat_b.len() < 3 {
            continue;
        }
        let mut s_min = f64::INFINITY;
        let mut s_max = f64::NEG_INFINITY;
        for &(ux, _) in &scratch.flat_b {
            if ux < s_min {
                s_min = ux;
            }
            if ux > s_max {
                s_max = ux;
            }
        }
        if s_max - s_min < 1e-9 {
            continue;
        }
        for (i, &(ux, lat)) in scratch.flat_b.iter().enumerate() {
            let dlon = (ux - shift).clamp(-180.0, 180.0);
            let x = cx + dlon * scale;
            let y = cy - (lat - cam_lat) * scale;
            push_cmd_1(d, if i == 0 { b'M' } else { b'L' }, x, y);
        }
        d.push_str("Z ");
    }
}

pub(crate) fn append_projected_ring_with_scratch(
    d: &mut String,
    ring: &[(f32, f32)],
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
    scratch: &mut RingScratch,
) {
    if ring.len() < 3 || !camera_valid(cam, width, height) {
        return;
    }
    let zoom = cam.zoom.clamp(0.5, 12.0);
    let cam_lat = cam.lat.clamp(-85.0, 85.0);

    match projection {
        MapProjection::Flat => {
            append_flat_ring(d, ring, cam, cam_lat, zoom, width, height, scratch);
        }
        MapProjection::Globe => {
            let frame = ProjectionFrame::new(projection, cam, width, height);
            append_globe_ring(d, ring, &frame, scratch);
        }
    }
}
