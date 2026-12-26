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
    let first = (scroll_top.max(0.0) / rh).floor() as usize;
    let visible = ((viewport_height.max(rh) / rh).ceil() as usize).saturating_add(1);
    let start = first.saturating_sub(overscan).min(total_rows);
    let end = first.saturating_add(visible).saturating_add(overscan).min(total_rows);
    let top_px = start as f64 * rh;
    let bottom_px = total_rows.saturating_sub(end) as f64 * rh;
    (start, end, top_px, bottom_px)
}
