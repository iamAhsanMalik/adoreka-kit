//! Exact forward/inverse math for Web Mercator and Natural Earth I projections,
//! plus Liang–Barsky 2D segment clipping against rectangular viewports.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// Maximum Web Mercator latitude in degrees (`atan(sinh(pi))`), where `y = ±pi`.
pub(crate) const MERCATOR_MAX_LAT: f64 = 85.051_128_78;

/// Half-width of the Natural Earth I projection in unit radians (`pi * 0.8707`).
pub(crate) const NE_MAX_X: f64 = PI * 0.8707;

/// Half-height of the Natural Earth I projection in unit radians (`y(pi/2)`).
pub(crate) const NE_MAX_Y: f64 = 1.422_390_506_730_6;

const NE_A0: f64 = 0.870_700;
const NE_A1: f64 = -0.131_979;
const NE_A2: f64 = -0.013_791;
const NE_A3: f64 = 0.003_971;
const NE_A4: f64 = -0.001_529;

const NE_B0: f64 = 1.007_226;
const NE_B1: f64 = 0.015_085;
const NE_B2: f64 = -0.044_475;
const NE_B3: f64 = 0.028_874;
const NE_B4: f64 = -0.005_916;

/// Projects latitude in degrees to Web Mercator `y` in `[-pi, pi]`.
#[inline]
pub(crate) fn mercator_y(lat_deg: f64) -> f64 {
    let phi = lat_deg.clamp(-MERCATOR_MAX_LAT, MERCATOR_MAX_LAT).to_radians();
    (FRAC_PI_4 + phi * 0.5).tan().ln()
}

/// Inverts Web Mercator `y` to latitude in degrees (`None` outside `±MERCATOR_MAX_LAT`).
#[inline]
pub(crate) fn mercator_inv_y(my: f64) -> Option<f64> {
    if !my.is_finite() {
        return None;
    }
    let lat = (2.0 * my.exp().atan() - FRAC_PI_2).to_degrees();
    if lat.is_finite() && lat.abs() <= MERCATOR_MAX_LAT + 1e-6 {
        Some(lat.clamp(-MERCATOR_MAX_LAT, MERCATOR_MAX_LAT))
    } else {
        None
    }
}

/// Evaluates the Natural Earth I horizontal width factor `A(phi)`.
#[inline]
fn ne_x_coeff(phi: f64) -> f64 {
    let phi2 = phi * phi;
    let phi4 = phi2 * phi2;
    NE_A0 + NE_A1 * phi2 + phi4 * (NE_A2 + phi4 * (NE_A3 * phi2 + NE_A4 * phi4))
}

/// Forward Natural Earth I projection from `(dlon_rad, phi)` to raw `(rx, ry)`.
#[inline]
pub(crate) fn natural_earth_raw(dlon_rad: f64, phi: f64) -> (f64, f64) {
    let phi2 = phi * phi;
    let phi4 = phi2 * phi2;
    let rx =
        dlon_rad * (NE_A0 + NE_A1 * phi2 + phi4 * (NE_A2 + phi4 * (NE_A3 * phi2 + NE_A4 * phi4)));
    let ry = phi * (NE_B0 + phi2 * (NE_B1 + phi4 * (NE_B2 + NE_B3 * phi2 + NE_B4 * phi4)));
    (rx, ry)
}

/// Inverse Natural Earth I projection via Newton–Raphson iteration.
/// Returns `Some((dlon_rad, phi))` when inside the projected world outline.
pub(crate) fn natural_earth_invert(rx: f64, ry: f64) -> Option<(f64, f64)> {
    if !rx.is_finite() || !ry.is_finite() || ry.abs() > NE_MAX_Y + 1e-6 {
        return None;
    }
    let mut phi = ry.clamp(-FRAC_PI_2, FRAC_PI_2);
    for _ in 0..25 {
        let phi2 = phi * phi;
        let phi4 = phi2 * phi2;
        let f = phi * (NE_B0 + phi2 * (NE_B1 + phi4 * (NE_B2 + NE_B3 * phi2 + NE_B4 * phi4))) - ry;
        let df = NE_B0
            + phi2
                * (3.0 * NE_B1 + phi4 * (7.0 * NE_B2 + 9.0 * NE_B3 * phi2 + 11.0 * NE_B4 * phi4));
        if !df.is_finite() || df.abs() < 1e-12 {
            return None;
        }
        let delta = f / df;
        phi -= delta;
        if delta.abs() <= 1e-12 {
            break;
        }
    }
    if !phi.is_finite() || phi.abs() > FRAC_PI_2 + 1e-6 {
        return None;
    }
    let phi = phi.clamp(-FRAC_PI_2, FRAC_PI_2);
    let denom = ne_x_coeff(phi);
    if !denom.is_finite() || denom.abs() < 1e-9 {
        return None;
    }
    let dlon_rad = rx / denom;
    if !dlon_rad.is_finite() || dlon_rad.abs() > PI + 1e-6 {
        return None;
    }
    Some((dlon_rad.clamp(-PI, PI), phi))
}

/// Clips a 2D segment `(x0, y0) -> (x1, y1)` against axis-aligned rectangle
/// `[min_x, max_x] × [min_y, max_y]` using Liang–Barsky parametric clipping.
// Explicit geometry coordinates keep the clipper allocation-free on hot route loops.
#[allow(clippy::too_many_arguments)]
pub(crate) fn clip_segment_rect(
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
) -> Option<(f64, f64, f64, f64)> {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let mut t0 = 0.0_f64;
    let mut t1 = 1.0_f64;
    let edges = [(-dx, x0 - min_x), (dx, max_x - x0), (-dy, y0 - min_y), (dy, max_y - y0)];
    for (p, q) in edges {
        if p.abs() <= 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    Some((x0 + t0 * dx, y0 + t0 * dy, x0 + t1 * dx, y0 + t1 * dy))
}
