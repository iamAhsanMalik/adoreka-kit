//! Optional `wasm32` HTML5 `Canvas2D` renderer for `world_map::Canvas`.
//!
//! Draws ocean gradients, graticules, 177-country Natural Earth polygons, great-circle routes
//! (with dash-flow animation), proportional markers (with pulse rings), and haloed country labels
//! onto a `HiDPI` `<canvas>`, caching the base layer so hover redraws are O(1) blits.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use adoreka_charts_core::world_map::{MapTheme, ProjectedWorldScene};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Path2d};

use super::super::context::{HoveredMapTarget, WorldMapContext};
use super::canvas2d_anim::{scene_has_animations, use_canvas_anim_effect};
use super::canvas2d_layers::{
    draw_countries, draw_country_labels, draw_ocean_and_graticule, draw_routes_and_markers,
};
use super::canvas2d_theme::{is_light_document_theme, is_light_map_theme};

#[derive(Default)]
struct WorldPathCache {
    scene_ref: Option<Weak<ProjectedWorldScene>>,
    graticule: Vec<Path2d>,
    countries: Vec<Option<Path2d>>,
    routes: Vec<Option<Path2d>>,
    base_canvas: Option<HtmlCanvasElement>,
    base_key: Option<(MapTheme, Option<String>, bool, u32, u32)>,
}

impl WorldPathCache {
    fn sync(&mut self, scene: &Rc<ProjectedWorldScene>) {
        let weak = Rc::downgrade(scene);
        if self.scene_ref.as_ref().is_some_and(|prev| Weak::ptr_eq(prev, &weak)) {
            return;
        }
        self.scene_ref = Some(weak);
        self.base_key = None;
        self.graticule =
            scene.graticule.iter().filter_map(|d| Path2d::new_with_path_string(d).ok()).collect();
        self.countries =
            scene.countries.iter().map(|c| Path2d::new_with_path_string(&c.d).ok()).collect();
        self.routes =
            scene.routes.iter().map(|r| Path2d::new_with_path_string(&r.d).ok()).collect();
    }

    fn ensure_base_canvas(
        &mut self,
        doc: &web_sys::Document,
        w: u32,
        h: u32,
    ) -> Option<HtmlCanvasElement> {
        let canvas = if let Some(c) = self.base_canvas.as_ref() {
            c.clone()
        } else {
            let c = doc.create_element("canvas").ok()?.dyn_into::<HtmlCanvasElement>().ok()?;
            self.base_canvas = Some(c.clone());
            c
        };
        if canvas.width() != w {
            canvas.set_width(w);
        }
        if canvas.height() != h {
            canvas.set_height(h);
        }
        Some(canvas)
    }
}

const MAX_CACHED_MAPS: usize = 8;

thread_local! {
    static PATH_CACHE: RefCell<HashMap<String, WorldPathCache>> = RefCell::new(HashMap::new());
}

pub(super) fn draw_world_map_canvas(
    canvas_id: &str,
    scene: &Rc<ProjectedWorldScene>,
    theme: MapTheme,
    selected_country: Option<&str>,
    hovered_country: Option<&str>,
    anim_phase: f64,
) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(el) = doc.get_element_by_id(canvas_id) else { return };
    let Ok(canvas) = el.clone().dyn_into::<HtmlCanvasElement>() else { return };
    let dpr = win.device_pixel_ratio().clamp(1.0, 3.0);
    let (tw, th) =
        ((scene.width * dpr).round().max(1.0) as u32, (scene.height * dpr).round().max(1.0) as u32);
    if canvas.width() != tw {
        canvas.set_width(tw);
    }
    if canvas.height() != th {
        canvas.set_height(th);
    }
    let Ok(Some(raw_ctx)) = canvas.get_context("2d") else { return };
    let Ok(ctx) = raw_ctx.dyn_into::<CanvasRenderingContext2d>() else { return };
    let light_mode = is_light_document_theme(Some(&el));
    let light_map = is_light_map_theme(theme, light_mode);
    let has_anim = scene_has_animations(scene);

    PATH_CACHE.with(|cell| {
        let mut map = cell.borrow_mut();
        if map.len() >= MAX_CACHED_MAPS && !map.contains_key(canvas_id) {
            map.retain(|_, entry| entry.scene_ref.as_ref().is_some_and(|w| w.strong_count() > 0));
            if map.len() >= MAX_CACHED_MAPS
                && let Some(evict) = map.keys().next().cloned()
            {
                map.remove(&evict);
            }
        }
        let cache = map.entry(canvas_id.to_owned()).or_default();
        cache.sync(scene);
        let key = (theme, selected_country.map(str::to_owned), light_mode, tw, th);
        let base_ok = cache.base_key.as_ref() == Some(&key) && cache.base_canvas.is_some();
        if !base_ok
            && let Some(base) = cache.ensure_base_canvas(&doc, tw, th)
            && let Ok(Some(braw)) = base.get_context("2d")
            && let Ok(bctx) = braw.dyn_into::<CanvasRenderingContext2d>()
        {
            let _ = bctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            bctx.clear_rect(0.0, 0.0, f64::from(tw), f64::from(th));
            let _ = bctx.scale(dpr, dpr);
            draw_ocean_and_graticule(&bctx, scene, &cache.graticule, theme, &el, light_mode);
            draw_countries(
                &bctx,
                scene,
                &cache.countries,
                theme,
                &el,
                light_mode,
                selected_country,
            );
            if !has_anim {
                draw_routes_and_markers(&bctx, scene, &cache.routes, light_map, 0.0);
            }
            draw_country_labels(&bctx, scene, theme, &el, light_mode);
            cache.base_key = Some(key);
        }
        let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.clear_rect(0.0, 0.0, f64::from(tw), f64::from(th));
        if let Some(ref base) = cache.base_canvas {
            let _ = ctx.draw_image_with_html_canvas_element(base, 0.0, 0.0);
        }
        let _ = ctx.scale(dpr, dpr);
        if has_anim {
            draw_routes_and_markers(&ctx, scene, &cache.routes, light_map, anim_phase);
        }
        if let Some(hov_name) = hovered_country
            && selected_country != Some(hov_name)
            && let Some((idx, _)) =
                scene.countries.iter().enumerate().find(|(_, c)| c.name == hov_name)
            && let Some(Some(path)) = cache.countries.get(idx)
        {
            ctx.save();
            ctx.set_stroke_style_str(if light_map { "#334155" } else { "#e2e8f0" });
            ctx.set_line_width(1.2);
            ctx.stroke_with_path(path);
            ctx.restore();
        }
    });
}

pub(super) fn draw_world_map_canvas_initial(ctx: &WorldMapContext) {
    let cid = ctx.canvas_element_id();
    let sc = Rc::clone(&ctx.scene.peek());
    let theme = *ctx.theme.peek();
    let sel = ctx.selected_country.peek().clone();
    let hov = match ctx.hovered_target.peek().as_ref() {
        Some(HoveredMapTarget::Country { name, .. }) => Some(name.clone()),
        _ => None,
    };
    draw_world_map_canvas(&cid, &sc, theme, sel.as_deref(), hov.as_deref(), 0.0);
}

pub(super) fn use_world_map_canvas_effect(ctx: &WorldMapContext) {
    let ctx = *ctx;
    let theme_tick = use_signal(|| 0u32);
    let anim_phase = use_signal(|| 0.0_f64);
    let _guard = use_hook(move || Rc::new(crate::chart::theme_bus::subscribe(theme_tick)));
    use_canvas_anim_effect(ctx.active_renderer() == "canvas", ctx.scene, anim_phase);
    use_effect(move || {
        let _ = *theme_tick.read();
        if ctx.active_renderer() != "canvas" {
            return;
        }
        let cid = ctx.canvas_element_id();
        let sc = Rc::clone(&ctx.scene.read());
        let theme = *ctx.theme.read();
        let sel = ctx.selected_country.read().clone();
        let hov = match ctx.hovered_target.read().as_ref() {
            Some(HoveredMapTarget::Country { name, .. }) => Some(name.clone()),
            _ => None,
        };
        let phase = if scene_has_animations(&sc) { *anim_phase.read() } else { 0.0 };
        draw_world_map_canvas(&cid, &sc, theme, sel.as_deref(), hov.as_deref(), phase);
    });
}
