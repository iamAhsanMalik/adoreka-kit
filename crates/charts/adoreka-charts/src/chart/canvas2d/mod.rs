//! Pure-Rust `web-sys` `HiDPI` HTML5 `Canvas2D` renderer with theme caching, sparse `Path2dCache`,
//! dirty context-state tracking, CSS client-size backing-store resolution, and zero-clone
//! offscreen PNG export (`export_scene_to_png_data_url` / `export_scene_rc_to_png_data_url`).

#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
mod draw;
#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
mod theme;

#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
pub(crate) use theme::Path2dCache;

#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
pub(crate) fn canvas_client_size(canvas_id: &str) -> Option<(i32, i32)> {
    let window = web_sys::window()?;
    let document = window.document()?;
    let el = document.get_element_by_id(canvas_id)?;
    Some((el.client_width(), el.client_height()))
}

#[cfg(all(target_arch = "wasm32", feature = "canvas"))]
pub(crate) fn draw_scene_to_canvas2d(
    canvas_id: &str,
    scene: &std::rc::Rc<adoreka_charts_core::SceneIr>,
    dim_marks: bool,
    theme_tick: u32,
    client_size: Option<(i32, i32)>,
    path_cache: &mut Path2dCache,
) -> bool {
    use wasm_bindgen::JsCast;
    let Some(window) = web_sys::window() else {
        return false;
    };
    let Some(document) = window.document() else {
        return false;
    };
    let Some(el) = document.get_element_by_id(canvas_id) else {
        return false;
    };
    let Ok(canvas) = el.clone().dyn_into::<web_sys::HtmlCanvasElement>() else {
        return false;
    };
    let dpr = window.device_pixel_ratio().clamp(1.0, 4.0);
    let resolved_size = client_size.or_else(|| Some((el.client_width(), el.client_height())));
    draw::draw_scene_to_canvas_el(draw::CanvasDrawOptions {
        window: &window,
        canvas: &canvas,
        style_el: &el,
        scene,
        dpr,
        theme_tick,
        fill_background: false,
        dim_marks,
        client_size: resolved_size,
        path_cache: Some(path_cache),
    });
    true
}

/// Zero-clone internal PNG export helper allowing callers to pass a specific DOM element ID
/// for theme style resolution.
pub(crate) fn export_scene_rc_to_png_data_url(
    scene_rc: &std::rc::Rc<adoreka_charts_core::SceneIr>,
    scale: f64,
    style_el_id: Option<&str>,
) -> Option<String> {
    #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
    {
        use wasm_bindgen::JsCast;
        let window = web_sys::window()?;
        let document = window.document()?;
        let el = document.create_element("canvas").ok()?;
        let canvas = el.dyn_into::<web_sys::HtmlCanvasElement>().ok()?;
        let style_el = style_el_id
            .and_then(|id| document.get_element_by_id(id))
            .or_else(|| document.query_selector("[data-chart]").ok().flatten())
            .or_else(|| document.query_selector("[data-theme]").ok().flatten())
            .or_else(|| document.query_selector("body").ok().flatten())
            .or_else(|| document.document_element())?;
        draw::draw_scene_to_canvas_el(draw::CanvasDrawOptions {
            window: &window,
            canvas: &canvas,
            style_el: &style_el,
            scene: scene_rc,
            dpr: scale,
            theme_tick: 0,
            fill_background: true,
            dim_marks: false,
            client_size: None,
            path_cache: None,
        });
        canvas.to_data_url_with_type("image/png").ok()
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "canvas")))]
    {
        let _ = (scene_rc, scale, style_el_id);
        None
    }
}

/// Renders any compiled [`adoreka_charts_core::SceneIr`] onto an offscreen `HiDPI` HTML5 `<canvas>`
/// on `wasm32` (with the `canvas` feature enabled) and returns a `data:image/png;base64,...` data
/// URL suitable for `<img>` preview or `<a download="chart.png">` downloads. Automatically
/// resolves readable light/dark surfaces even when `--dx-chart-surface` is not defined on the
/// root element. Returns `None` on non-wasm targets or when the `canvas` feature is disabled.
#[must_use]
pub fn export_scene_to_png_data_url(
    scene: &adoreka_charts_core::SceneIr,
    scale: f64,
) -> Option<String> {
    #[cfg(all(target_arch = "wasm32", feature = "canvas"))]
    {
        let scene_rc = std::rc::Rc::new(scene.clone());
        export_scene_rc_to_png_data_url(&scene_rc, scale, None)
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "canvas")))]
    {
        let _ = (scene, scale);
        None
    }
}
