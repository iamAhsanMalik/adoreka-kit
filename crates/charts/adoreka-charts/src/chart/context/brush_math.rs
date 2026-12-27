//! Pure-Rust range math helpers for chart brush zoom and horizontal panning.

/// Computes the next inclusive brush range when zooming in or out around `anchor_ratio`
/// in `[0.0, 1.0]`. Returns `Ok(None)` when zooming out reaches the full dataset (`0..=total-1`).
pub(super) fn compute_zoom_range(
    current: Option<(usize, usize)>,
    total: usize,
    anchor_ratio: f64,
    zoom_in: bool,
) -> Option<(usize, usize)> {
    if total < 4 {
        return current;
    }
    let max_idx = total - 1;
    let (lo, hi) = current.map_or((0, max_idx), |(l, h)| (l.min(max_idx), h.min(max_idx)));
    let span = hi.saturating_sub(lo).max(2);
    let factor = if zoom_in { 0.8 } else { 1.25 };
    let next_span = ((span as f64) * factor).round() as usize;
    let target_span = next_span.clamp(2, max_idx);
    if target_span >= max_idx {
        return None;
    }
    let ratio = if anchor_ratio.is_finite() { anchor_ratio.clamp(0.0, 1.0) } else { 0.5 };
    let anchor = lo + ((span as f64) * ratio).round() as usize;
    let left_len = ((target_span as f64) * ratio).round() as usize;
    let mut new_lo = anchor.saturating_sub(left_len);
    let mut new_hi = new_lo.saturating_add(target_span);
    if new_hi > max_idx {
        new_hi = max_idx;
        new_lo = max_idx.saturating_sub(target_span);
    }
    Some((new_lo, new_hi))
}

/// Shifts an inclusive `(lo, hi)` brush window by `delta_buckets` while preserving its span
/// and clamping within `0..=total-1`.
pub(super) fn compute_pan_range(
    current: (usize, usize),
    total: usize,
    delta_buckets: isize,
) -> (usize, usize) {
    if total < 2 {
        return current;
    }
    let max_idx = total - 1;
    let lo = current.0.min(max_idx);
    let hi = current.1.min(max_idx);
    let span = hi.saturating_sub(lo);
    let max_lo = max_idx.saturating_sub(span);
    let new_lo = lo.saturating_add_signed(delta_buckets).min(max_lo);
    (new_lo, new_lo + span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_in_and_out_around_center_and_edges() {
        let zoomed = compute_zoom_range(None, 100, 0.5, true).expect("should zoom in");
        assert!(zoomed.1 - zoomed.0 < 99);
        assert!(zoomed.0 > 0 && zoomed.1 < 99);

        let full = compute_zoom_range(Some((5, 95)), 100, 0.5, false);
        assert_eq!(full, None);

        let left_edge = compute_zoom_range(None, 50, 0.0, true).expect("should zoom left");
        assert_eq!(left_edge.0, 0);

        let right_edge = compute_zoom_range(None, 50, 1.0, true).expect("should zoom right");
        assert_eq!(right_edge.1, 49);
    }

    #[test]
    fn pan_preserves_span_and_clamps() {
        assert_eq!(compute_pan_range((10, 30), 100, 5), (15, 35));
        assert_eq!(compute_pan_range((10, 30), 100, -50), (0, 20));
        assert_eq!(compute_pan_range((80, 99), 100, 25), (80, 99));
    }
}
