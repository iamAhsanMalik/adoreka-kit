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
    if !width.is_finite()
        || !height.is_finite()
        || !viewport_w.is_finite()
        || !viewport_h.is_finite()
        || width <= 0.0
        || height <= 0.0
        || viewport_w <= 0.0
        || viewport_h <= 0.0
    {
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
    if max_pos < margin || pos < margin {
        margin
    } else if pos > max_pos {
        max_pos
    } else {
        pos
    }
}

/// Focuses `mounted` cross-platform (Web/Desktop/Blitz) or falls back to DOM ID lookup on `wasm32`.
pub(crate) fn focus_mounted(
    mounted: Option<std::rc::Rc<dioxus::prelude::MountedData>>,
    fallback_id: &str,
) {
    let has_scope =
        dioxus_vdom::Runtime::try_current().and_then(|rt| rt.try_current_scope_id()).is_some();
    if let Some(node) = mounted
        && has_scope
    {
        dioxus::prelude::spawn(async move {
            let _ = node.set_focus(true).await;
        });
    } else {
        focus_element_by_id(fallback_id);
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

/// Writes `text` to the system clipboard via the typed `web-sys` Clipboard API on `wasm32`.
///
/// Returns `true` when the browser clipboard API was invoked, or `false` on non-WASM targets
/// or when no browser `Window` is available. Zero `document::eval`.
pub fn copy_text_to_clipboard(text: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen::closure::Closure;

        thread_local! {
            static NOOP_CATCH: Closure<dyn FnMut(wasm_bindgen::JsValue)> = Closure::new(|_| {});
        }

        let Some(window) = web_sys::window() else {
            return false;
        };
        let Ok(raw) = js_sys::Reflect::get(
            &window.navigator(),
            &wasm_bindgen::JsValue::from_str("clipboard"),
        ) else {
            return false;
        };
        if raw.is_undefined() || raw.is_null() {
            return false;
        }
        let Ok(clipboard) = raw.dyn_into::<web_sys::Clipboard>() else {
            return false;
        };
        let promise = clipboard.write_text(text);
        NOOP_CATCH.with(|cb| {
            let _ = promise.catch(cb);
        });
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = text;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_axis_enforces_positive_margin_floor() {
        assert_eq!(clamp_axis(5, 500, 16), 16);
        assert_eq!(clamp_axis(-20, 500, 16), 16);
        assert_eq!(clamp_axis(600, 500, 16), 500);
        assert_eq!(clamp_axis(120, 500, 16), 120);
        assert_eq!(clamp_axis(10, 8, 16), 16);
    }
}
