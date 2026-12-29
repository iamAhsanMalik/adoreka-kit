//! `O(log N)` zero-allocation tooltip analytics and idle peak callout geometry.

use super::super::ir::{HitBucket, HitMode, PeakCallout, SceneIr, TooltipAnalytics};

#[inline]
fn bucket_summary(b: &HitBucket) -> Option<f64> {
    b.summary_value()
}

#[inline]
fn pct_change_safe(cur: f64, denom: f64, min_denom: f64) -> Option<f64> {
    let d = denom.abs();
    if d <= min_denom || !d.is_finite() {
        return None;
    }
    let diff = cur - denom;
    let pct = if diff.is_finite() {
        (diff / d) * 100.0
    } else {
        let half_diff = cur * 0.5 - denom * 0.5;
        let half_d = d * 0.5;
        if half_d > 0.0 && half_diff.is_finite() {
            (half_diff / half_d) * 100.0
        } else {
            return None;
        }
    };
    pct.is_finite().then_some(pct)
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Computes rich tooltip analytics (rank, % delta vs prev, % share, vs average) for any hovered
/// bucket in `O(log N)` time with zero heap allocations using precomputed `SceneStats`.
pub fn compute_tooltip_analytics(scene: &SceneIr, bucket: &HitBucket) -> TooltipAnalytics {
    let count = scene.hit_buckets.len();
    let has_stats = scene.stats.bucket_totals.len() == count && count > 0;

    let slot = if scene.hit_buckets.get(bucket.index).is_some_and(|b| b.index == bucket.index) {
        Some(bucket.index)
    } else {
        scene.hit_buckets.iter().position(|b| b.index == bucket.index)
    };

    let (cur_opt, sum_abs, sum_signed, finite_count, rank, prev_total) = if has_stats {
        let cur_opt = slot
            .and_then(|i| scene.stats.bucket_totals.get(i).copied())
            .filter(|v| v.is_finite())
            .or_else(|| bucket_summary(bucket));
        let prev = slot.and_then(|i| {
            if i > 0 {
                scene.stats.bucket_totals.get(i - 1).copied().filter(|v| v.is_finite())
            } else {
                None
            }
        });
        let fc = scene.stats.sorted_desc_totals.len();
        let rank = if let Some(cur) = cur_opt {
            let avg_abs = if fc > 0 { scene.stats.sum_abs / fc as f64 } else { 0.0 };
            let tie_tol = cur.abs().max(avg_abs) * 1e-9;
            let threshold = if (cur + tie_tol).is_finite() { cur + tie_tol } else { cur };
            scene.stats.sorted_desc_totals.partition_point(|&v| v > threshold) + 1
        } else {
            fc.max(1)
        };
        (cur_opt, scene.stats.sum_abs, scene.stats.sum_signed, fc, rank, prev)
    } else {
        let cur_opt = bucket_summary(bucket);
        let cur = cur_opt.unwrap_or(0.0);
        let mut s_abs = 0.0_f64;
        let mut s_signed = 0.0_f64;
        let mut fc = 0usize;
        let mut higher = 0usize;
        let mut prev: Option<f64> = None;
        let mut last: Option<f64> = None;
        for b in &scene.hit_buckets {
            let t_opt = bucket_summary(b);
            if b.index == bucket.index {
                prev = last;
            }
            if let Some(t) = t_opt {
                s_abs += t.abs();
                s_signed += t;
                fc += 1;
                if cur_opt.is_some() && t > cur {
                    let scale = cur.abs().max(t.abs());
                    let half_diff = (t * 0.5 - cur * 0.5).abs();
                    if half_diff > scale * 0.5e-9 {
                        higher += 1;
                    }
                }
            }
            last = t_opt;
        }
        let rank = if cur_opt.is_some() { higher + 1 } else { fc.max(1) };
        (cur_opt, s_abs, s_signed, fc, rank, prev)
    };

    let avg_all = if finite_count == 0 { 0.0 } else { sum_signed / finite_count as f64 };

    let min_denom = (sum_abs * 1e-12).max(0.0);
    let (cur_total, prev_pct, vs_avg_pct, share_of_all) = if let Some(cur) = cur_opt {
        let p = prev_total.and_then(|prev| pct_change_safe(cur, prev, min_denom));
        let va = pct_change_safe(cur, avg_all, min_denom);
        let sh = if sum_abs > 0.0 && sum_abs.is_finite() {
            let v = (cur.abs() / sum_abs) * 100.0;
            v.is_finite().then_some(v)
        } else {
            None
        };
        (cur, p, va, sh)
    } else {
        (f64::NAN, None, None, None)
    };
    let row_max = bucket
        .rows
        .iter()
        .map(|r| if r.raw.is_finite() { r.raw.abs() } else { 0.0 })
        .fold(0.0_f64, f64::max);
    let row_sum: f64 =
        bucket.rows.iter().map(|r| if r.raw.is_finite() { r.raw.abs() } else { 0.0 }).sum();

    TooltipAnalytics {
        cur_total,
        rank,
        count: finite_count,
        prev_pct,
        vs_avg_pct,
        share_of_all,
        row_max,
        row_sum,
    }
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Computes idle peak/slice leader-line callout arrow geometry, formatted with `scene.format_value`.
/// Skips buckets where neither `primary_value` nor any row is finite (so all-`NaN` buckets never
/// beat negative buckets).
pub fn compute_peak_callout(scene: &SceneIr) -> Option<PeakCallout> {
    if scene.hit_buckets.is_empty() {
        return None;
    }
    let total_all: f64 = if scene.stats.bucket_totals.len() == scene.hit_buckets.len() {
        scene.stats.sum_abs
    } else {
        scene.hit_buckets.iter().filter_map(|b| bucket_summary(b).map(f64::abs)).sum()
    };
    if !scene.width.is_finite()
        || !scene.height.is_finite()
        || scene.width <= 0.0
        || scene.height <= 0.0
    {
        return None;
    }

    let (best, best_val) = scene
        .hit_buckets
        .iter()
        .filter_map(|b| bucket_summary(b).map(|v| (b, v)))
        .max_by(|(_, va), (_, vb)| va.total_cmp(vb))?;

    let color = best
        .rows
        .iter()
        .filter(|r| r.py.is_some_and(f64::is_finite))
        .min_by(|a, b| a.py.unwrap_or(f64::INFINITY).total_cmp(&b.py.unwrap_or(f64::INFINITY)))
        .or_else(|| best.rows.first())
        .map_or_else(|| "#6366f1".into(), |r| r.color.to_string());
    let short_lbl: String = best.label.chars().take(14).collect();

    match scene.hit_mode {
        HitMode::CartesianX | HitMode::Cartesian2D => {
            let ax = best.x?;
            let ay = best
                .rows
                .iter()
                .filter_map(|r| r.py)
                .filter(|v| v.is_finite())
                .fold(f64::INFINITY, f64::min);
            let ay = if ay.is_finite() { ay } else { scene.plot_box.y + 28.0 };
            let text = format!("Peak: {short_lbl} · {}", scene.format_value(best_val));
            let max_bw = (scene.width - 16.0).clamp(1.0, 176.0);
            let min_bw = 60.0_f64.min(max_bw);
            let box_w = ((text.chars().count() as f64) * 6.2 + 18.0).clamp(min_bw, max_bw);
            let on_right = ax < scene.width * 0.62;
            let tx = (if on_right { ax + 36.0 } else { ax - box_w - 44.0 })
                .clamp(8.0, (scene.width - box_w - 8.0).max(8.0));
            let ty = if ay < 42.0 && scene.height > 80.0 {
                (ay + 14.0).clamp(4.0, (scene.height - 30.0).max(4.0))
            } else {
                (ay - 38.0).clamp(4.0, (scene.height - 30.0).max(4.0))
            };
            let ex = if ax < tx {
                tx
            } else if ax > tx + box_w {
                tx + box_w
            } else {
                ax
            };
            let ey = if ax >= tx && ax <= tx + box_w {
                if ay < ty { ty } else { ty + 22.0 }
            } else {
                ty + 11.0
            };
            Some(PeakCallout { ax, ay, kx: None, ky: None, ex, ey, tx, ty, box_w, text, color })
        }
        HitMode::PolarSlice => {
            let mid_rad = f64::midpoint(best.start_deg?, best.end_deg?).to_radians();
            let cx = scene.width * 0.5;
            let cy = scene.height * 0.5;
            let r = best.out_r.unwrap_or(75.0);
            let ax = cx + mid_rad.cos() * (r * 0.92);
            let ay = cy + mid_rad.sin() * (r * 0.92);
            let kx = cx + mid_rad.cos() * (r + 16.0);
            let ky = cy + mid_rad.sin() * (r + 16.0);
            let share = if total_all > 0.0 {
                ((best_val.abs() / total_all) * 100.0).round() as i64
            } else {
                0
            };
            let text = format!("{short_lbl} · {share}%");
            let max_bw = (scene.width - 16.0).clamp(1.0, 156.0);
            let min_bw = 60.0_f64.min(max_bw);
            let box_w = ((text.chars().count() as f64) * 6.3 + 16.0).clamp(min_bw, max_bw);
            let on_right = mid_rad.cos() >= 0.0;
            let tx = (if on_right { kx + 10.0 } else { kx - box_w - 10.0 })
                .clamp(6.0, (scene.width - box_w - 6.0).max(6.0));
            let ty = (ky - 11.0).clamp(6.0, (scene.height - 26.0).max(6.0));
            Some(PeakCallout {
                ax,
                ay,
                kx: Some(kx),
                ky: Some(ky),
                ex: if on_right { tx } else { tx + box_w },
                ey: ty + 11.0,
                tx,
                ty,
                box_w,
                text,
                color,
            })
        }
        _ => None,
    }
}
