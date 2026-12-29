//! Precomputed per-frame camera trigonometry and viewport constants shared across
//! ring clipping, polyline projection, and point projection for all map projections.

use std::f64::consts::TAU;

use crate::world_map::geodesy::wrap_dlon;

use super::clip::{RingScratch, append_planar_ring};
use super::formulas::{MERCATOR_MAX_LAT, NE_MAX_X, NE_MAX_Y, mercator_y, natural_earth_raw};
use super::globe_clip::append_globe_ring;
use super::polyline::{project_globe_polyline, project_planar_polyline};
use super::{MapCamera, MapProjection, ProjectedPoint, camera_valid};

/// Precomputed per-frame camera trigonometry and viewport constants so projecting
/// 177 countries and graticules avoids recomputing `sin_cos()` / `to_radians()` per vertex.
#[derive(Clone, Copy)]
pub(crate) struct ProjectionFrame {
    pub projection: MapProjection,
    pub cam_lon: f64,
    pub cam_lat: f64,
    pub zoom: f64,
    pub width: f64,
    pub height: f64,
    pub cx: f64,
    pub cy: f64,
    pub scale: f64,
    pub merc_scale: f64,
    pub cam_my: f64,
    pub ne_scale: f64,
    pub cam_ne_y: f64,
    pub r: f64,
    pub lam0: f64,
    pub sin_p0: f64,
    pub cos_p0: f64,
    pub valid: bool,
}

impl ProjectionFrame {
    pub(crate) fn new(projection: MapProjection, cam: MapCamera, width: f64, height: f64) -> Self {
        let valid = camera_valid(cam, width, height);
        let zoom = if cam.zoom.is_finite() { cam.zoom.clamp(0.5, 12.0) } else { 1.0 };
        let cam_lat = if cam.lat.is_finite() { cam.lat.clamp(-85.0, 85.0) } else { 0.0 };
        let cam_lon = if cam.lon.is_finite() { wrap_dlon(cam.lon) } else { 0.0 };
        let (sin_p0, cos_p0) = cam_lat.to_radians().sin_cos();
        let (_, cam_ne_y) = natural_earth_raw(0.0, cam_lat.to_radians());
        let merc_scale = (width / TAU).min(height / TAU) * zoom;
        let ne_scale = (width / (2.0 * NE_MAX_X)).min(height / (2.0 * NE_MAX_Y)) * zoom;
        Self {
            projection,
            cam_lon,
            cam_lat,
            zoom,
            width,
            height,
            cx: width * 0.5,
            cy: height * 0.5,
            scale: (width / 360.0).min(height / 180.0) * zoom,
            merc_scale,
            cam_my: mercator_y(cam_lat.clamp(-MERCATOR_MAX_LAT, MERCATOR_MAX_LAT)),
            ne_scale,
            cam_ne_y,
            r: (width.min(height) * 0.44) * zoom,
            lam0: cam_lon.to_radians(),
            sin_p0,
            cos_p0,
            valid,
        }
    }

    /// Projects an already-unwrapped `dlon` (relative to `cam_lon`) and `lat` (degrees)
    /// for planar projections (`Flat`, `NaturalEarth`, `Mercator`).
    #[inline]
    pub(super) fn project_unwrapped(&self, dlon: f64, lat: f64) -> (f64, f64) {
        let lat_c = lat.clamp(-90.0, 90.0);
        match self.projection {
            MapProjection::Mercator => {
                let x = self.cx + dlon.to_radians() * self.merc_scale;
                let y = self.cy - (mercator_y(lat_c) - self.cam_my) * self.merc_scale;
                (x, y)
            }
            MapProjection::NaturalEarth => {
                let (rx, ry) = natural_earth_raw(dlon.to_radians(), lat_c.to_radians());
                (self.cx + rx * self.ne_scale, self.cy - (ry - self.cam_ne_y) * self.ne_scale)
            }
            MapProjection::Flat | MapProjection::Globe => {
                (self.cx + dlon * self.scale, self.cy - (lat_c - self.cam_lat) * self.scale)
            }
        }
    }

    #[inline]
    pub(crate) fn project(&self, lon: f64, lat: f64) -> ProjectedPoint {
        if !self.valid || !lon.is_finite() || !lat.is_finite() {
            return ProjectedPoint { x: 0.0, y: 0.0, visible: false };
        }
        let lat = lat.clamp(-90.0, 90.0);
        if self.projection == MapProjection::Globe {
            let (sin_phi, cos_phi) = lat.to_radians().sin_cos();
            let (sin_d, cos_d) = (lon - self.cam_lon).to_radians().sin_cos();
            let cos_c = self.sin_p0 * sin_phi + self.cos_p0 * cos_phi * cos_d;
            let x = self.cx + self.r * cos_phi * sin_d;
            let y = self.cy - self.r * (self.cos_p0 * sin_phi - self.sin_p0 * cos_phi * cos_d);
            return ProjectedPoint { x, y, visible: cos_c >= 0.0 };
        }
        let dlon = wrap_dlon(lon - self.cam_lon);
        let (x, y) = self.project_unwrapped(dlon, lat);
        ProjectedPoint {
            x,
            y,
            visible: x >= -40.0 && x <= self.width + 40.0 && y >= -40.0 && y <= self.height + 40.0,
        }
    }

    #[inline]
    pub(crate) fn append_ring(
        &self,
        d: &mut String,
        ring: &[(f32, f32)],
        scratch: &mut RingScratch,
    ) {
        if ring.len() < 3 || !self.valid {
            return;
        }
        match self.projection {
            MapProjection::Globe => append_globe_ring(d, ring, self, scratch),
            MapProjection::Flat | MapProjection::NaturalEarth | MapProjection::Mercator => {
                append_planar_ring(d, ring, self, scratch);
            }
        }
    }

    pub(crate) fn project_polyline(&self, pts: &[(f64, f64)]) -> String {
        if pts.len() < 2 || !self.valid {
            return String::new();
        }
        match self.projection {
            MapProjection::Globe => project_globe_polyline(self, pts),
            MapProjection::Flat | MapProjection::NaturalEarth | MapProjection::Mercator => {
                project_planar_polyline(self, pts)
            }
        }
    }
}
