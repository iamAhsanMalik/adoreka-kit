//! Forward/inverse map projections for orthographic 3D Globe, equirectangular Flat,
//! Natural Earth I, and Web Mercator maps, with exact antimeridian polygon ring splitting,
//! circular horizon arc clipping (Globe), and clipped SLERP route polylines.

mod clip;
mod formulas;
mod frame;
mod globe_clip;
mod polyline;
mod region;

use std::fmt;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::world_map::geodesy::wrap_dlon;

pub(crate) use clip::RingScratch;
use clip::append_projected_ring_with_scratch;
use formulas::{mercator_inv_y, natural_earth_invert};
pub(crate) use frame::ProjectionFrame;
pub use region::{MapRegion, fit_bounds, interpolate_camera};

/// Map projection mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MapProjection {
    /// Orthographic 3D sphere with exact `rz = 0` circular horizon arc clipping.
    #[default]
    Globe,
    /// Equirectangular plate carrée flat map with antimeridian ring splitting.
    Flat,
    /// Natural Earth I pseudocylindrical compromise projection.
    NaturalEarth,
    /// Spherical Web Mercator (EPSG:3857) clamped to `±85.0511°` latitude.
    Mercator,
}

impl MapProjection {
    /// All built-in map projections in display order.
    pub const ALL: &'static [Self] = &[Self::Globe, Self::Flat, Self::NaturalEarth, Self::Mercator];

    /// Stable kebab-case identifier for `data-*` attributes and display formatting.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Globe => "globe",
            Self::Flat => "flat",
            Self::NaturalEarth => "natural-earth",
            Self::Mercator => "mercator",
        }
    }

    /// Human-readable display label for toolbar controls.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Globe => "Globe",
            Self::Flat => "Flat",
            Self::NaturalEarth => "Natural Earth",
            Self::Mercator => "Mercator",
        }
    }

    /// Returns `true` for 2D planar projections (`Flat`, `NaturalEarth`, `Mercator`).
    pub const fn is_planar(self) -> bool {
        !matches!(self, Self::Globe)
    }
}

impl fmt::Display for MapProjection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Interactive camera state in WGS84 degrees and zoom multiplier.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MapCamera {
    /// Configured `lon` value (lon).
    pub lon: f64,
    /// Configured `lat` value (lat).
    pub lat: f64,
    /// Configured `zoom` value (zoom).
    pub zoom: f64,
}

impl Default for MapCamera {
    fn default() -> Self {
        Self { lon: 68.0, lat: 20.0, zoom: 1.08 }
    }
}

/// Projected 2D point in SVG viewBox coordinates with hemisphere visibility flag.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ProjectedPoint {
    /// Configured `x` value (x).
    pub x: f64,
    /// Configured `y` value (y).
    pub y: f64,
    /// Configured `visible` value (visible).
    pub visible: bool,
}

#[inline]
pub(super) fn camera_valid(cam: MapCamera, width: f64, height: f64) -> bool {
    cam.lon.is_finite()
        && cam.lat.is_finite()
        && cam.zoom.is_finite()
        && width.is_finite()
        && height.is_finite()
        && width > 0.0
        && height > 0.0
}

/// Projects `(lon, lat)` in degrees to 2D SVG coordinates with visibility flag.
#[must_use]
pub fn project_point(
    lon: f64,
    lat: f64,
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
) -> ProjectedPoint {
    ProjectionFrame::new(projection, cam, width, height).project(lon, lat)
}

/// Exact inverse projection from SVG viewBox `(x, y)` back to WGS84 `(lon, lat)` degrees.
/// Returns `None` if inputs/camera are non-finite, `(x, y)` lies outside the projected globe
/// disk or Natural Earth outline, or latitude falls outside valid projection bounds.
#[must_use]
pub fn unproject_point(
    x: f64,
    y: f64,
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
) -> Option<(f64, f64)> {
    if !x.is_finite() || !y.is_finite() || !camera_valid(cam, width, height) {
        return None;
    }
    let frame = ProjectionFrame::new(projection, cam, width, height);
    match projection {
        MapProjection::Flat => {
            if frame.scale <= 1e-9 || !frame.scale.is_finite() {
                return None;
            }
            let lon = wrap_dlon(frame.cam_lon + (x - frame.cx) / frame.scale);
            let lat = frame.cam_lat - (y - frame.cy) / frame.scale;
            if (-90.0..=90.0).contains(&lat) { Some((lon, lat)) } else { None }
        }
        MapProjection::Mercator => {
            if frame.merc_scale <= 1e-9 || !frame.merc_scale.is_finite() {
                return None;
            }
            let dlon_rad = (x - frame.cx) / frame.merc_scale;
            let my = frame.cam_my - (y - frame.cy) / frame.merc_scale;
            let lat = mercator_inv_y(my)?;
            Some((wrap_dlon(frame.cam_lon + dlon_rad.to_degrees()), lat))
        }
        MapProjection::NaturalEarth => {
            if frame.ne_scale <= 1e-9 || !frame.ne_scale.is_finite() {
                return None;
            }
            let rx = (x - frame.cx) / frame.ne_scale;
            let ry = frame.cam_ne_y - (y - frame.cy) / frame.ne_scale;
            let (dlon_rad, phi) = natural_earth_invert(rx, ry)?;
            Some((wrap_dlon(frame.cam_lon + dlon_rad.to_degrees()), phi.to_degrees()))
        }
        MapProjection::Globe => {
            let r = frame.r;
            if r <= 1e-9 || !r.is_finite() {
                return None;
            }
            let nx = (x - frame.cx) / r;
            let ny = (frame.cy - y) / r;
            let rho2 = nx * nx + ny * ny;
            if !rho2.is_finite() || rho2 > 1.0 {
                return None;
            }
            let rho = rho2.sqrt();
            if rho < 1e-12 {
                return Some((frame.cam_lon, frame.cam_lat));
            }
            let c = rho.clamp(0.0, 1.0).asin();
            let (sin_c, cos_c) = c.sin_cos();
            let lat = (cos_c * frame.sin_p0 + (ny * sin_c * frame.cos_p0) / rho)
                .clamp(-1.0, 1.0)
                .asin()
                .to_degrees();
            let dlon = (nx * sin_c).atan2(rho * frame.cos_p0 * cos_c - ny * frame.sin_p0 * sin_c);
            Some((wrap_dlon(frame.cam_lon + dlon.to_degrees()), lat))
        }
    }
}

/// Appends a single closed polygon ring `(lon, lat)` to `d` with exact 3D orthographic
/// horizon arc clipping (`rz = 0`) on Globe and antimeridian polygon splitting on planar maps.
pub fn append_projected_ring(
    d: &mut String,
    ring: &[(f32, f32)],
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
) {
    let mut scratch = RingScratch::with_capacity(ring.len() + 4);
    append_projected_ring_with_scratch(d, ring, projection, cam, width, height, &mut scratch);
}

/// Projects an open polyline (such as a graticule parallel or SLERP route) into an SVG path.
pub fn project_polyline_path(
    pts: &[(f64, f64)],
    projection: MapProjection,
    cam: MapCamera,
    width: f64,
    height: f64,
) -> String {
    ProjectionFrame::new(projection, cam, width, height).project_polyline(pts)
}
