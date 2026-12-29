//! Orthographic 3D Globe horizon clipping on `rz = 0` with exact circular horizon arc
//! emission (`large-arc-flag` for >180° spans), Antarctica seam removal, and CW multi-lobe
//! horizon arc stitching.

use std::f64::consts::{PI, TAU};

use crate::math::push_f64_1;

use super::ProjectionFrame;
use super::clip::{RingScratch, push_cmd_1};

/// One visible contiguous boundary arc between a horizon `entry` and `exit` point.
#[derive(Clone)]
pub(super) struct GlobeArc {
    entry: (f64, f64, f64),
    interior: Vec<(f64, f64)>,
    exit: (f64, f64, f64),
}

#[derive(Clone, Copy)]
struct RimEvent {
    angle: f64,
    is_exit: bool,
    arc_idx: usize,
}

/// Emits a clockwise (`sweep = 1`) SVG circular horizon arc from `(ax, ay)` to `(bx, by)`,
/// setting `large-arc-flag = 1` whenever the CW angular span exceeds `180°`.
#[inline]
// Explicit circle geometry coordinates avoid allocating a wrapper struct in the hot loop.
#[allow(clippy::too_many_arguments)]
fn push_horizon_arc(d: &mut String, ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, r: f64) {
    if (ax - bx).hypot(ay - by) < 1e-3 {
        return;
    }
    let a_out = (ay - cy).atan2(ax - cx);
    let a_in = (by - cy).atan2(bx - cx);
    let cw_delta = (a_in - a_out).rem_euclid(TAU);
    if cw_delta < 1e-6 || (TAU - cw_delta) < 1e-6 {
        return;
    }
    let large_arc = if cw_delta > PI { '1' } else { '0' };
    d.push('A');
    push_f64_1(d, r);
    d.push(' ');
    push_f64_1(d, r);
    d.push_str(" 0 ");
    d.push(large_arc);
    d.push_str(" 1 ");
    push_f64_1(d, bx);
    d.push(' ');
    push_f64_1(d, by);
    d.push(' ');
}

/// Converts `(lon, lat)` into camera-relative 3D orthographic coordinates `(rx, ry, rz)` where
/// `rz >= 0` is the front hemisphere, `rx` points right, and `ry` points up on the unit sphere.
#[inline]
pub(super) fn globe_cam_xyz(
    lon_deg: f64,
    lat_deg: f64,
    lam0: f64,
    sin_p0: f64,
    cos_p0: f64,
) -> (f64, f64, f64) {
    let (sin_d, cos_d) = (lon_deg.to_radians() - lam0).sin_cos();
    let (sin_phi, cos_phi) = lat_deg.clamp(-90.0, 90.0).to_radians().sin_cos();
    let rx = cos_phi * sin_d;
    let ry = cos_p0 * sin_phi - sin_p0 * cos_phi * cos_d;
    let rz = sin_p0 * sin_phi + cos_p0 * cos_phi * cos_d;
    (rx, ry, rz)
}

/// Exact horizon intersection on `rz = 0`, normalized to the unit globe rim (`rx^2 + ry^2 = 1`).
#[inline]
pub(super) fn horizon_clip_point(
    a: (f64, f64, f64),
    b: (f64, f64, f64),
    cx: f64,
    cy: f64,
    r: f64,
) -> (f64, f64) {
    let denom = a.2 - b.2;
    let t = if denom.abs() > 1e-12 { (a.2 / denom).clamp(0.0, 1.0) } else { 0.5 };
    let ix = a.0 + t * (b.0 - a.0);
    let iy = a.1 + t * (b.1 - a.1);
    let len = ix.hypot(iy).max(1e-12);
    (cx + r * (ix / len), cy - r * (iy / len))
}

/// Strips artificial equirectangular pole-cut vertices (e.g. Antarctica's `(±180, -90)` seam)
/// and consecutive 3D spherical duplicates into `out`.
fn sanitize_sphere_ring(
    slice: &[(f32, f32)],
    frame: &ProjectionFrame,
    out: &mut Vec<(f64, f64, f64)>,
) {
    out.clear();
    let n = slice.len();
    for i in 0..n {
        let (lon, lat) = (f64::from(slice[i].0), f64::from(slice[i].1));
        let prev_lon = f64::from(slice[(i + n - 1) % n].0);
        let next_lon = f64::from(slice[(i + 1) % n].0);
        let is_pole_cut = lat.abs() >= 89.999
            && (lon.abs() >= 179.999 || prev_lon.abs() >= 179.999 || next_lon.abs() >= 179.999);
        if is_pole_cut {
            continue;
        }
        let v = globe_cam_xyz(lon, lat, frame.lam0, frame.sin_p0, frame.cos_p0);
        if let Some(&last) = out.last()
            && (v.0 - last.0).abs() < 1e-9
            && (v.1 - last.1).abs() < 1e-9
            && (v.2 - last.2).abs() < 1e-9
        {
            continue;
        }
        out.push(v);
    }
    while out.len() >= 2 {
        let first = out[0];
        let last = out[out.len() - 1];
        if (first.0 - last.0).abs() < 1e-9
            && (first.1 - last.1).abs() < 1e-9
            && (first.2 - last.2).abs() < 1e-9
        {
            out.pop();
        } else {
            break;
        }
    }
}

fn emit_arc_points(d: &mut String, arc: &GlobeArc, move_first: bool) {
    push_cmd_1(d, if move_first { b'M' } else { b'L' }, arc.entry.0, arc.entry.1);
    for &(x, y) in &arc.interior {
        push_cmd_1(d, b'L', x, y);
    }
    push_cmd_1(d, b'L', arc.exit.0, arc.exit.1);
}

fn stitch_and_emit_arcs(d: &mut String, arcs: &[GlobeArc], cx: f64, cy: f64, r: f64) {
    if arcs.len() == 1 {
        let arc = &arcs[0];
        emit_arc_points(d, arc, true);
        push_horizon_arc(d, arc.exit.0, arc.exit.1, arc.entry.0, arc.entry.1, cx, cy, r);
        d.push_str("Z ");
        return;
    }

    let mut events = Vec::with_capacity(arcs.len() * 2);
    for (idx, arc) in arcs.iter().enumerate() {
        events.push(RimEvent { angle: arc.entry.2, is_exit: false, arc_idx: idx });
        events.push(RimEvent { angle: arc.exit.2, is_exit: true, arc_idx: idx });
    }
    events.sort_by(|a, b| a.angle.total_cmp(&b.angle).then_with(|| a.is_exit.cmp(&b.is_exit)));

    // Map each arc's exit to the next entry moving CW (increasing angle) along the horizon rim.
    let mut next_arc = vec![0usize; arcs.len()];
    let mut assigned_entry = vec![false; arcs.len()];
    let m = events.len();
    for (pos, ev) in events.iter().enumerate() {
        if !ev.is_exit {
            continue;
        }
        let mut chosen = ev.arc_idx;
        for step in 1..=m {
            let cand = events[(pos + step) % m];
            if !cand.is_exit && !assigned_entry[cand.arc_idx] {
                chosen = cand.arc_idx;
                break;
            }
        }
        assigned_entry[chosen] = true;
        next_arc[ev.arc_idx] = chosen;
    }

    let mut visited = vec![false; arcs.len()];
    for start in 0..arcs.len() {
        if visited[start] {
            continue;
        }
        let mut cur = start;
        let mut first = true;
        for _ in 0..=arcs.len() {
            if visited[cur] {
                break;
            }
            visited[cur] = true;
            emit_arc_points(d, &arcs[cur], first);
            first = false;
            let nxt = next_arc[cur];
            let ex = arcs[cur].exit;
            let en = arcs[nxt].entry;
            push_horizon_arc(d, ex.0, ex.1, en.0, en.1, cx, cy, r);
            cur = nxt;
            if cur == start {
                break;
            }
        }
        d.push_str("Z ");
    }
}

pub(super) fn append_globe_ring(
    d: &mut String,
    ring: &[(f32, f32)],
    frame: &ProjectionFrame,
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

    let r = frame.r;
    let cx = frame.cx;
    let cy = frame.cy;
    sanitize_sphere_ring(slice, frame, &mut scratch.globe_xyz);
    let pts = &scratch.globe_xyz;
    let n = pts.len();
    if n < 3 {
        return;
    }

    let Some(first_invis) = pts.iter().position(|v| v.2 < 0.0) else {
        // Entire ring is visible on the front hemisphere with pole seam already stripped.
        for (i, v) in pts.iter().enumerate() {
            push_cmd_1(d, if i == 0 { b'M' } else { b'L' }, cx + r * v.0, cy - r * v.1);
        }
        d.push_str("Z ");
        return;
    };

    let mut arcs: Vec<GlobeArc> = Vec::new();
    let mut current: Option<GlobeArc> = None;
    let mut prev = pts[first_invis];
    let mut prev_vis = false;

    for step in 1..=n {
        let cur = pts[(first_invis + step) % n];
        let cur_vis = cur.2 >= 0.0;
        match (prev_vis, cur_vis) {
            (false, true) => {
                let (ix, iy) = horizon_clip_point(prev, cur, cx, cy, r);
                let angle = (iy - cy).atan2(ix - cx);
                current = Some(GlobeArc {
                    entry: (ix, iy, angle),
                    interior: vec![(cx + r * cur.0, cy - r * cur.1)],
                    exit: (ix, iy, angle),
                });
            }
            (true, true) => {
                if let Some(arc) = current.as_mut() {
                    arc.interior.push((cx + r * cur.0, cy - r * cur.1));
                }
            }
            (true, false) => {
                if let Some(mut arc) = current.take() {
                    let (ix, iy) = horizon_clip_point(prev, cur, cx, cy, r);
                    arc.exit = (ix, iy, (iy - cy).atan2(ix - cx));
                    arcs.push(arc);
                }
            }
            (false, false) => {}
        }
        prev = cur;
        prev_vis = cur_vis;
    }

    if !arcs.is_empty() {
        stitch_and_emit_arcs(d, &arcs, cx, cy, r);
    }
}
