//! Orthographic 3D Globe horizon clipping on `rz = 0` with circular horizon arc emission.

use crate::math::push_f64_1;

use super::ProjectionFrame;
use super::clip::{RingScratch, push_cmd_1};

#[derive(Clone, Copy)]
pub(super) enum GlobeVert {
    Interior(f64, f64),
    Exit(f64, f64),
    Entry(f64, f64),
}

impl GlobeVert {
    #[inline]
    fn xy(self) -> (f64, f64) {
        match self {
            Self::Interior(x, y) | Self::Exit(x, y) | Self::Entry(x, y) => (x, y),
        }
    }
}

#[inline]
// Internal geometry/rendering helper taking explicit coordinate and layout parameters.
#[allow(clippy::too_many_arguments)]
fn push_horizon_arc(d: &mut String, ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64, r: f64) {
    if (ax - bx).hypot(ay - by) < 1e-3 {
        return;
    }
    // In SVG screen coordinates (+x right, +y down), a positive 2D cross product from
    // globe-center-relative A to B corresponds to the shorter clockwise arc (sweep = 1).
    let cross = (ax - cx) * (by - cy) - (ay - cy) * (bx - cx);
    let sweep = if cross >= 0.0 { '1' } else { '0' };
    d.push('A');
    push_f64_1(d, r);
    d.push(' ');
    push_f64_1(d, r);
    d.push_str(" 0 0 ");
    d.push(sweep);
    d.push(' ');
    push_f64_1(d, bx);
    d.push(' ');
    push_f64_1(d, by);
    d.push(' ');
}

/// Converts `(lon, lat)` into camera-relative 3D orthographic coordinates `(rx, ry, rz)` where
/// `rz >= 0` is the front hemisphere, `rx` points right, and `ry` points up on the unit sphere.
#[inline]
fn globe_cam_xyz(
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
fn horizon_clip_point(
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
    let n = slice.len();
    if n < 3 || !slice.iter().all(|&(lo, la)| lo.is_finite() && la.is_finite()) {
        return;
    }

    let r = frame.r;
    let cx = frame.cx;
    let cy = frame.cy;
    let lam0 = frame.lam0;
    let sin_p0 = frame.sin_p0;
    let cos_p0 = frame.cos_p0;

    scratch.globe_verts.clear();
    let mut prev_v =
        globe_cam_xyz(f64::from(slice[n - 1].0), f64::from(slice[n - 1].1), lam0, sin_p0, cos_p0);
    let mut prev_vis = prev_v.2 >= 0.0;

    for &(lon, lat) in slice {
        let cur_v = globe_cam_xyz(f64::from(lon), f64::from(lat), lam0, sin_p0, cos_p0);
        let cur_vis = cur_v.2 >= 0.0;
        if cur_vis {
            if !prev_vis {
                let (ix, iy) = horizon_clip_point(prev_v, cur_v, cx, cy, r);
                scratch.globe_verts.push(GlobeVert::Entry(ix, iy));
            }
            scratch.globe_verts.push(GlobeVert::Interior(cx + r * cur_v.0, cy - r * cur_v.1));
        } else if prev_vis {
            let (ix, iy) = horizon_clip_point(prev_v, cur_v, cx, cy, r);
            scratch.globe_verts.push(GlobeVert::Exit(ix, iy));
        }
        prev_v = cur_v;
        prev_vis = cur_vis;
    }

    let verts = &scratch.globe_verts;
    if verts.len() < 3 {
        return;
    }

    let (x0, y0) = verts[0].xy();
    push_cmd_1(d, b'M', x0, y0);
    for i in 1..verts.len() {
        match (verts[i - 1], verts[i]) {
            (GlobeVert::Exit(ax, ay), GlobeVert::Entry(bx, by)) => {
                push_horizon_arc(d, ax, ay, bx, by, cx, cy, r);
            }
            (_, cur) => {
                let (x, y) = cur.xy();
                push_cmd_1(d, b'L', x, y);
            }
        }
    }
    if let (GlobeVert::Exit(ax, ay), GlobeVert::Entry(bx, by)) = (verts[verts.len() - 1], verts[0])
    {
        push_horizon_arc(d, ax, ay, bx, by, cx, cy, r);
    }
    d.push_str("Z ");
}
