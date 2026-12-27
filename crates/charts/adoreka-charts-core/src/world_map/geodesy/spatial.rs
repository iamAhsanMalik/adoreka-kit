//! Ray-casting point-in-polygon detection and nearest-country lookup over bundled
//! Natural Earth 1:110m country boundaries.

use std::sync::OnceLock;

use crate::world_map::COUNTRIES;

use super::{distance_km, wrap_dlon};

/// Cached unit-sphere vertex entry used for fast open-water nearest-country search.
struct SphereVertex {
    name: &'static str,
    lon: f64,
    lat: f64,
    ux: f64,
    uy: f64,
    uz: f64,
}

static UNIT_SPHERE_VERTICES: OnceLock<Vec<SphereVertex>> = OnceLock::new();

fn unit_sphere_vertices() -> &'static [SphereVertex] {
    UNIT_SPHERE_VERTICES.get_or_init(|| {
        let mut verts = Vec::new();
        let mut push_vert = |name: &'static str, lon: f64, lat: f64| {
            let (sin_lat, cos_lat) = lat.clamp(-90.0, 90.0).to_radians().sin_cos();
            let (sin_lon, cos_lon) = lon.to_radians().sin_cos();
            verts.push(SphereVertex {
                name,
                lon,
                lat,
                ux: cos_lat * cos_lon,
                uy: cos_lat * sin_lon,
                uz: sin_lat,
            });
        };
        for c in COUNTRIES {
            push_vert(c.name, c.centroid_lon, c.centroid_lat);
            for ring in c.rings {
                for &(vlon, vlat) in *ring {
                    push_vert(c.name, f64::from(vlon), f64::from(vlat));
                }
            }
        }
        verts
    })
}

/// Northward ray-casting point-in-polygon test in longitude-wrapped coordinates relative to
/// `lon`. Returning the matched ring's bounding-box area allows enclaves (e.g. Lesotho inside
/// South Africa) to take precedence over their enclosing country.
fn point_in_ring_bbox_area(lon: f64, lat: f64, ring: &[(f32, f32)]) -> Option<f64> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    let mut inside = false;
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;

    let mut dx1 = wrap_dlon(f64::from(ring[n - 1].0) - lon);
    let mut y1 = f64::from(ring[n - 1].1);

    for &(vlon, vlat) in ring {
        let dx2 = wrap_dlon(f64::from(vlon) - lon);
        let y2 = f64::from(vlat);

        if dx2 < min_x {
            min_x = dx2;
        }
        if dx2 > max_x {
            max_x = dx2;
        }
        if y2 < min_y {
            min_y = y2;
        }
        if y2 > max_y {
            max_y = y2;
        }

        // Ignore edges that cross the antipodal ±180° meridian relative to `lon`.
        let span = dx2 - dx1;
        if span.abs() <= 180.0 && ((dx1 <= 0.0 && dx2 > 0.0) || (dx2 <= 0.0 && dx1 > 0.0)) {
            let y_int = y1 + (-dx1 / span) * (y2 - y1);
            if y_int > lat {
                inside = !inside;
            }
        }

        dx1 = dx2;
        y1 = y2;
    }

    if inside { Some(((max_x - min_x) * (max_y - min_y)).max(0.0)) } else { None }
}

type CountryBbox = (f64, f64, f64, f64, bool);

/// Cached per-country `(min_lon, max_lon, min_lat, max_lat, crosses_antimeridian)` bounding boxes
/// enabling O(1) fast-rejection of ~98% of countries during pointer-move hover hit-testing.
fn country_bboxes() -> &'static [CountryBbox] {
    static BBOXES: std::sync::OnceLock<Vec<CountryBbox>> = std::sync::OnceLock::new();
    BBOXES.get_or_init(|| {
        COUNTRIES
            .iter()
            .map(|c| {
                let mut min_lon = f64::INFINITY;
                let mut max_lon = f64::NEG_INFINITY;
                let mut min_lat = f64::INFINITY;
                let mut max_lat = f64::NEG_INFINITY;
                let mut crosses = false;
                for ring in c.rings {
                    let mut prev_lon: Option<f64> = None;
                    for &(vlon, vlat) in *ring {
                        let lon = f64::from(vlon);
                        let lat = f64::from(vlat);
                        if lon < min_lon {
                            min_lon = lon;
                        }
                        if lon > max_lon {
                            max_lon = lon;
                        }
                        if lat < min_lat {
                            min_lat = lat;
                        }
                        if lat > max_lat {
                            max_lat = lat;
                        }
                        if let Some(pl) = prev_lon
                            && (lon - pl).abs() > 180.0
                        {
                            crosses = true;
                        }
                        prev_lon = Some(lon);
                    }
                }
                if (max_lon - min_lon) > 180.0 {
                    crosses = true;
                }
                (min_lon, max_lon, min_lat, max_lat, crosses)
            })
            .collect()
    })
}

/// Returns the [`COUNTRIES`] index containing `(lon, lat)` via ray-casting point-in-polygon
/// detection (smallest bounding-box ring wins for enclaves like Lesotho inside South Africa).
/// Returns `None` over open water or for non-finite coordinates.
pub fn country_index_at_lon_lat(lon: f64, lat: f64) -> Option<usize> {
    if !lon.is_finite() || !lat.is_finite() {
        return None;
    }
    let lon = wrap_dlon(lon);
    let lat = lat.clamp(-90.0, 90.0);
    let bboxes = country_bboxes();

    let mut best_inside: Option<(usize, f64)> = None;
    for (idx, c) in COUNTRIES.iter().enumerate() {
        let (min_lon, max_lon, min_lat, max_lat, crosses) = bboxes[idx];
        if lat < min_lat || lat > max_lat {
            continue;
        }
        if !crosses && (lon < min_lon || lon > max_lon) {
            continue;
        }
        for ring in c.rings {
            if let Some(area) = point_in_ring_bbox_area(lon, lat, ring)
                && best_inside.is_none_or(|(_, best_area)| area < best_area)
            {
                best_inside = Some((idx, area));
            }
        }
    }
    best_inside.map(|(idx, _)| idx)
}

/// Returns the Natural Earth country name containing `(lon, lat)`, or `None` over open water.
#[must_use]
pub fn country_at_lon_lat(lon: f64, lat: f64) -> Option<&'static str> {
    country_index_at_lon_lat(lon, lat).map(|idx| COUNTRIES[idx].name)
}

/// Resolves the country containing `(lon, lat)` via point-in-polygon ray-casting (returning
/// `0.0` km distance for interior hits), or falls back to the nearest Natural Earth coastline
/// vertex by exact geodesic Haversine distance when `(lon, lat)` lies over open water or in a
/// border gap.
#[must_use]
pub fn nearest_country(lon: f64, lat: f64) -> Option<(&'static str, f64)> {
    if !lon.is_finite() || !lat.is_finite() {
        return None;
    }
    let lon = wrap_dlon(lon);
    let lat = lat.clamp(-90.0, 90.0);

    // 1. Interior point-in-polygon check (smallest containing ring wins for enclaves).
    if let Some(idx) = country_index_at_lon_lat(lon, lat) {
        return Some((COUNTRIES[idx].name, 0.0));
    }

    // 2. Ocean / border-gap fallback: maximize spherical unit-vector dot product
    //    (mathematically equivalent to minimizing exact geodesic Haversine distance).
    let (sin_lat, cos_lat) = lat.to_radians().sin_cos();
    let (sin_lon, cos_lon) = lon.to_radians().sin_cos();
    let ux = cos_lat * cos_lon;
    let uy = cos_lat * sin_lon;
    let uz = sin_lat;

    let mut best: Option<(&'static str, f64, f64, f64)> = None;
    for v in unit_sphere_vertices() {
        let dot = ux * v.ux + uy * v.uy + uz * v.uz;
        if dot.is_finite() && best.is_none_or(|(_, best_dot, _, _)| dot > best_dot) {
            best = Some((v.name, dot, v.lon, v.lat));
        }
    }

    best.map(|(name, _, vlon, vlat)| (name, distance_km(lon, lat, vlon, vlat)))
}
