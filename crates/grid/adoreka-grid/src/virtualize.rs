//! Fixed-height spacer row window calculation for smooth grid virtualization.

/// Computes `(start_idx, end_idx, top_spacer_px, bottom_spacer_px)` for a virtualized table body.
pub fn virtual_window(
    total_rows: usize,
    row_height: f64,
    viewport_height: f64,
    scroll_top: f64,
    overscan: usize,
) -> (usize, usize, f64, f64) {
    let rh = row_height.max(1.0);
    if total_rows == 0 {
        return (0, 0, 0.0, 0.0);
    }
    // Non-negative finite pixel offsets divided by `rh >= 1.0` convert safely via saturating cast.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let first = (scroll_top.max(0.0) / rh).floor() as usize;
    // Viewport height >= `rh >= 1.0`, so quotient is non-negative and bounded.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let visible = ((viewport_height.max(rh) / rh).ceil() as usize).saturating_add(1);
    let start = first.saturating_sub(overscan).min(total_rows);
    let end = first.saturating_add(visible).saturating_add(overscan).min(total_rows);
    // Row counts and spacer offsets fit comfortably within `f64` mantissa precision.
    #[allow(clippy::cast_precision_loss)]
    let top_px = start as f64 * rh;
    // Row counts and spacer offsets fit comfortably within `f64` mantissa precision.
    #[allow(clippy::cast_precision_loss)]
    let bottom_px = total_rows.saturating_sub(end) as f64 * rh;
    (start, end, top_px, bottom_px)
}
