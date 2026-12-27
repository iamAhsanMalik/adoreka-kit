//! `O(log N)` hit-testing, precomputed `O(log N)` zero-allocation tooltip analytics,
//! and idle peak callout geometry (respecting custom `SceneIr::formatter`).

mod metrics;
#[cfg(test)]
mod tests;

use super::ir::{HitBucket, HitMode, SceneIr};

pub use metrics::{compute_peak_callout, compute_tooltip_analytics};

fn nearest_sorted_index(
    buckets: &[HitBucket],
    target: f64,
    axis: fn(&HitBucket) -> f64,
) -> Option<usize> {
    if buckets.is_empty() {
        return None;
    }
    let pos = buckets.partition_point(|b| axis(b) < target);
    if pos == 0 {
        return Some(0);
    }
    if pos >= buckets.len() {
        return Some(buckets.len() - 1);
    }
    let d_prev = (axis(&buckets[pos - 1]) - target).abs();
    let d_curr = (axis(&buckets[pos]) - target).abs();
    Some(if d_prev <= d_curr { pos - 1 } else { pos })
}

fn bucket_min_dist_sq(b: &HitBucket, rel_x: f64, rel_y: f64) -> f64 {
    let mut best = f64::INFINITY;
    for row in &b.rows {
        if let (Some(px), Some(py)) = (row.px, row.py)
            && px.is_finite()
            && py.is_finite()
        {
            let d2 = (px - rel_x).powi(2) + (py - rel_y).powi(2);
            if d2 < best {
                best = d2;
            }
        }
    }
    if best.is_finite() {
        return best;
    }
    if let (Some(bx), Some(by)) = (b.x, b.y)
        && bx.is_finite()
        && by.is_finite()
    {
        return (bx - rel_x).powi(2) + (by - rel_y).powi(2);
    }
    f64::INFINITY
}

fn nearest_2d_sorted_x(buckets: &[HitBucket], rel_x: f64, rel_y: f64) -> Option<usize> {
    if buckets.is_empty() {
        return None;
    }
    let center = buckets.partition_point(|b| b.x.unwrap_or(0.0) < rel_x);
    let mut best_idx = None;
    let mut best_d2 = f64::INFINITY;

    for (i, b) in buckets.iter().enumerate().skip(center) {
        let dx = b.x.unwrap_or(0.0) - rel_x;
        if dx * dx > best_d2 {
            break;
        }
        let d2 = bucket_min_dist_sq(b, rel_x, rel_y);
        if d2 < best_d2 {
            best_d2 = d2;
            best_idx = Some(i);
        }
    }
    for (i, b) in buckets.iter().enumerate().take(center).rev() {
        let dx = rel_x - b.x.unwrap_or(0.0);
        if dx * dx > best_d2 {
            break;
        }
        let d2 = bucket_min_dist_sq(b, rel_x, rel_y);
        if d2 < best_d2 {
            best_d2 = d2;
            best_idx = Some(i);
        }
    }
    best_idx
}

#[inline]
fn angle_in_arc(deg: f64, start_deg: f64, end_deg: f64) -> bool {
    if end_deg <= start_deg {
        return false;
    }
    if end_deg - start_deg >= 360.0 {
        return true;
    }
    (deg >= start_deg && deg <= end_deg) || (deg + 360.0 >= start_deg && deg + 360.0 <= end_deg)
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Zero-clone pointer hit-testing returning the matching bucket index in `scene.hit_buckets`.
/// Uses `O(log N)` binary search (`partition_point`) for sorted Cartesian axes and exact
/// geometric matching for all polar modes.
pub fn hit_test_scene_index(scene: &SceneIr, rel_x: f64, rel_y: f64) -> Option<usize> {
    if scene.hit_buckets.is_empty() || !rel_x.is_finite() || !rel_y.is_finite() {
        return None;
    }
    match scene.hit_mode {
        HitMode::CartesianX => {
            if rel_x < scene.plot_box.x - 10.0 || rel_x > scene.plot_box.x + scene.plot_box.w + 10.0
            {
                return None;
            }
            nearest_sorted_index(&scene.hit_buckets, rel_x, |b| b.x.unwrap_or(0.0))
        }
        HitMode::Cartesian2D => {
            if rel_x < scene.plot_box.x - 10.0
                || rel_x > scene.plot_box.x + scene.plot_box.w + 10.0
                || rel_y < scene.plot_box.y - 10.0
                || rel_y > scene.plot_box.y + scene.plot_box.h + 10.0
            {
                return None;
            }
            nearest_2d_sorted_x(&scene.hit_buckets, rel_x, rel_y)
        }
        HitMode::CartesianY => {
            if rel_y < scene.plot_box.y - 10.0 || rel_y > scene.plot_box.y + scene.plot_box.h + 10.0
            {
                return None;
            }
            nearest_sorted_index(&scene.hit_buckets, rel_y, |b| b.y.unwrap_or(0.0))
        }
        HitMode::PolarSlice => {
            let dx = rel_x - scene.width * 0.5;
            let dy = rel_y - scene.height * 0.5;
            let dist = dx.hypot(dy);
            let mut deg = dy.atan2(dx).to_degrees();
            if deg < -90.0 {
                deg += 360.0;
            }
            scene.hit_buckets.iter().position(|b| {
                let in_r = b.in_r.unwrap_or(0.0);
                let out_r = b.out_r.unwrap_or(0.0);
                let s = b.start_deg.unwrap_or(0.0);
                let e = b.end_deg.unwrap_or(0.0);
                dist >= in_r && dist <= out_r + 6.0 && deg >= s && deg <= e
            })
        }
        HitMode::PolarRing => {
            let (cx, cy, max_r) = if scene.plot_box.w > 0.0 && scene.plot_box.h > 0.0 {
                (
                    scene.plot_box.x + scene.plot_box.w * 0.5,
                    scene.plot_box.y + scene.plot_box.h * 0.5,
                    scene.plot_box.w.min(scene.plot_box.h) * 0.5 + 12.0,
                )
            } else {
                (scene.width * 0.5, scene.height * 0.5, scene.width.min(scene.height) * 0.5 + 12.0)
            };
            let dx = rel_x - cx;
            let dy = rel_y - cy;
            let dist = dx.hypot(dy);
            if dist > max_r {
                return None;
            }
            let mut deg = dy.atan2(dx).to_degrees() + 90.0;
            if deg < 0.0 {
                deg += 360.0;
            }
            let is_semi = scene.hit_buckets.iter().all(|b| {
                matches!(
                    (b.start_deg, b.end_deg),
                    (Some(s), Some(e)) if s >= 269.0 && e <= 451.0
                )
            });
            if is_semi && rel_y > cy + 4.0 {
                return None;
            }
            if let Some(strict) = scene.hit_buckets.iter().position(|b| {
                let in_r = b.in_r.unwrap_or(0.0);
                let out_r = b.out_r.unwrap_or(0.0);
                if dist < in_r || dist > out_r {
                    return false;
                }
                match (b.start_deg, b.end_deg) {
                    (Some(s), Some(e)) => angle_in_arc(deg, s, e),
                    _ => true,
                }
            }) {
                return Some(strict);
            }
            scene
                .hit_buckets
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    let in_r = b.in_r.unwrap_or(0.0);
                    let out_r = b.out_r.unwrap_or(0.0);
                    let radial_hit = dist >= (in_r - 4.0).max(0.0) && dist <= out_r + 4.0;
                    if !radial_hit {
                        return false;
                    }
                    match (b.start_deg, b.end_deg) {
                        (Some(s), Some(e)) => angle_in_arc(deg, s, e),
                        _ => true,
                    }
                })
                .min_by(|(_, a), (_, b)| {
                    let ma = f64::midpoint(a.in_r.unwrap_or(0.0), a.out_r.unwrap_or(0.0));
                    let mb = f64::midpoint(b.in_r.unwrap_or(0.0), b.out_r.unwrap_or(0.0));
                    (dist - ma).abs().total_cmp(&(dist - mb).abs())
                })
                .map(|(i, _)| i)
        }
        HitMode::PolarRadar => {
            let cx = scene.width * 0.5;
            let cy = scene.height * 0.5;
            let max_r = (scene.width.min(scene.height) * 0.5) + 16.0;
            if (rel_x - cx).hypot(rel_y - cy) > max_r {
                return None;
            }
            scene
                .hit_buckets
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    let da = (a.x.unwrap_or(0.0) - rel_x).hypot(a.y.unwrap_or(0.0) - rel_y);
                    let db = (b.x.unwrap_or(0.0) - rel_x).hypot(b.y.unwrap_or(0.0) - rel_y);
                    da.total_cmp(&db)
                })
                .map(|(i, _)| i)
        }
    }
}

/// Pointer hit-testing on a compiled [`SceneIr`], returning a cloned [`HitBucket`].
/// Uses `O(log N)` binary search for sorted Cartesian axes and linear scan for polar modes.
pub fn hit_test_scene(scene: &SceneIr, rel_x: f64, rel_y: f64) -> Option<HitBucket> {
    hit_test_scene_index(scene, rel_x, rel_y).map(|i| scene.hit_buckets[i].clone())
}
