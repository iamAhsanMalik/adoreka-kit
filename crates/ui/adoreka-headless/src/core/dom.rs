//! Target-dispatched typed DOM utilities (zero `document::eval`).

/// Result of checking whether an `<img>` element already finished loading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageLoadStatus {
    /// Still loading or not yet mounted.
    Pending,
    /// Successfully loaded with non-zero natural dimensions.
    Loaded,
    /// Failed to load.
    Error,
    /// Browser image inspection is unavailable on this target.
    Unsupported,
}

/// Clamps an anchor `(x, y)` so a floating popup of `(width, height)` remains inside the viewport.
pub fn clamp_point_to_viewport(
    x: i32,
    y: i32,
    width: f64,
    height: f64,
    viewport_w: f64,
    viewport_h: f64,
    margin: i32,
) -> (i32, i32) {
    if width <= 0.0 || height <= 0.0 || viewport_w <= 0.0 || viewport_h <= 0.0 {
        return (x, y);
    }
    let margin = margin.max(0);
    let max_x = (viewport_w - width - f64::from(margin)).floor() as i32;
    let max_y = (viewport_h - height - f64::from(margin)).floor() as i32;

    let cx = clamp_axis(x, max_x, margin);
    let cy = clamp_axis(y, max_y, margin);
    (cx, cy)
}

const fn clamp_axis(pos: i32, max_pos: i32, margin: i32) -> i32 {
    if max_pos < margin || pos < 0 {
        margin
    } else if pos > max_pos {
        max_pos
    } else {
        pos
    }
}

#[cfg(target_arch = "wasm32")]
#[path = "dom_web.rs"]
mod dom_web;
#[cfg(target_arch = "wasm32")]
pub(crate) use dom_web::*;

#[cfg(not(target_arch = "wasm32"))]
#[path = "dom_stub.rs"]
mod dom_stub;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use dom_stub::*;
