//! Clipped SVG polyline emission for great-circle routes and graticules across
//! orthographic Globe (exact `rz = 0` horizon clipping) and planar projections
//! (antimeridian splitting + Liang–Barsky viewport clipping).

use crate::world_map::geodesy::wrap_dlon;

use super::ProjectionFrame;
use super::clip::push_cmd_1;
use super::formulas::clip_segment_rect;
use super::globe_clip::{globe_cam_xyz, horizon_clip_point};

const VIEWPORT_PAD: f64 = 40.0;

#[inline]
fn emit_clipped_segment(
    d: &mut String,
    a: (f64, f64),
    b: (f64, f64),
    frame: &ProjectionFrame,
    last_end: &mut Option<(f64, f64)>,
) {
    let min_x = -VIEWPORT_PAD;
    let min_y = -VIEWPORT_PAD;
    let max_x = frame.width + VIEWPORT_PAD;
    let max_y = frame.height + VIEWPORT_PAD;
    let Some((x0, y0, x1, y1)) = clip_segment_rect(a.0, a.1, b.0, b.1, min_x, min_y, max_x, max_y)
    else {
        *last_end = None;
        return;
    };
    let continuous = last_end.is_some_and(|(lx, ly)| (lx - x0).hypot(ly - y0) <= 0.25);
    if !continuous {
        push_cmd_1(d, b'M', x0, y0);
    }
    if (x1 - x0).hypot(y1 - y0) > 1e-4 || !continuous {
        push_cmd_1(d, b'L', x1, y1);
    }
    *last_end = Some((x1, y1));
}

pub(super) fn project_globe_polyline(frame: &ProjectionFrame, pts: &[(f64, f64)]) -> String {
    let mut d = String::with_capacity(pts.len() * 14);
    let mut last_end: Option<(f64, f64)> = None;
    let mut prev: Option<(f64, f64, f64)> = None;

    for &(lon, lat) in pts {
        if !lon.is_finite() || !lat.is_finite() {
            prev = None;
            last_end = None;
            continue;
        }
        let cur = globe_cam_xyz(lon, lat, frame.lam0, frame.sin_p0, frame.cos_p0);
        if let Some(p) = prev {
            let p_vis = p.2 >= 0.0;
            let c_vis = cur.2 >= 0.0;
            match (p_vis, c_vis) {
                (true, true) => {
                    let a = (frame.cx + frame.r * p.0, frame.cy - frame.r * p.1);
                    let b = (frame.cx + frame.r * cur.0, frame.cy - frame.r * cur.1);
                    emit_clipped_segment(&mut d, a, b, frame, &mut last_end);
                }
                (true, false) => {
                    let a = (frame.cx + frame.r * p.0, frame.cy - frame.r * p.1);
                    let b = horizon_clip_point(p, cur, frame.cx, frame.cy, frame.r);
                    emit_clipped_segment(&mut d, a, b, frame, &mut last_end);
                    last_end = None;
                }
                (false, true) => {
                    let a = horizon_clip_point(p, cur, frame.cx, frame.cy, frame.r);
                    let b = (frame.cx + frame.r * cur.0, frame.cy - frame.r * cur.1);
                    last_end = None;
                    emit_clipped_segment(&mut d, a, b, frame, &mut last_end);
                }
                (false, false) => {
                    last_end = None;
                }
            }
        }
        prev = Some(cur);
    }
    d
}

pub(super) fn project_planar_polyline(frame: &ProjectionFrame, pts: &[(f64, f64)]) -> String {
    let mut d = String::with_capacity(pts.len() * 14);
    let mut last_end: Option<(f64, f64)> = None;
    let mut prev: Option<(f64, f64)> = None;

    for &(lon, lat) in pts {
        if !lon.is_finite() || !lat.is_finite() {
            prev = None;
            last_end = None;
            continue;
        }
        let dlon = wrap_dlon(lon - frame.cam_lon);
        let lat_c = lat.clamp(-90.0, 90.0);
        if let Some((p_dlon, p_lat)) = prev {
            let diff = dlon - p_dlon;
            if diff.abs() > 180.0 {
                // Split segment exactly on the ±180° antimeridian relative to `cam_lon`.
                let wrapped = wrap_dlon(diff);
                let cross_lat = if wrapped >= 0.0 {
                    let t = if wrapped.abs() > 1e-12 {
                        ((180.0 - p_dlon) / wrapped).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    p_lat + t * (lat_c - p_lat)
                } else {
                    let t = if wrapped.abs() > 1e-12 {
                        ((-180.0 - p_dlon) / wrapped).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    p_lat + t * (lat_c - p_lat)
                };
                let (exit_u, entry_u) =
                    if wrapped >= 0.0 { (180.0, -180.0) } else { (-180.0, 180.0) };
                let a = frame.project_unwrapped(p_dlon, p_lat);
                let exit = frame.project_unwrapped(exit_u, cross_lat);
                emit_clipped_segment(&mut d, a, exit, frame, &mut last_end);
                last_end = None;
                let entry = frame.project_unwrapped(entry_u, cross_lat);
                let b = frame.project_unwrapped(dlon, lat_c);
                emit_clipped_segment(&mut d, entry, b, frame, &mut last_end);
            } else {
                let a = frame.project_unwrapped(p_dlon, p_lat);
                let b = frame.project_unwrapped(dlon, lat_c);
                emit_clipped_segment(&mut d, a, b, frame, &mut last_end);
            }
        }
        prev = Some((dlon, lat_c));
    }
    d
}
