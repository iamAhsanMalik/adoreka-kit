//! Optional `wasm32` HTML5 `Canvas2D` renderer for `world_map::Canvas`.
//!
//! Draws ocean gradients, graticules, 177-country Natural Earth polygons, great-circle routes,
//! proportional markers, and progressive country labels onto a HiDPI `<canvas>`, keeping the
//! lightweight selection/callout overlay in SVG for crisp text & DOM accessibility.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use adoreka_charts_core::world_map::{MapProjection, MapTheme, ProjectedWorldScene, RouteMode};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Path2d};

use super::super::context::{HoveredMapTarget, WorldMapContext};

#[derive(Default)]
struct WorldPathCache {
    scene_ref: Option<Weak<ProjectedWorldScene>>,
    graticule: Vec<Path2d>,
    countries: Vec<Option<Path2d>>,
    routes: Vec<Option<Path2d>>,
}

impl WorldPathCache {
    fn sync(&mut self, scene: &Rc<ProjectedWorldScene>) {
        let weak = Rc::downgrade(scene);
        if self.scene_ref.as_ref().is_some_and(|prev| Weak::ptr_eq(prev, &weak)) {
            return;
        }
        self.scene_ref = Some(weak);
        self.graticule =
            scene.graticule.iter().filter_map(|d| Path2d::new_with_path_string(d).ok()).collect();
        self.countries =
            scene.countries.iter().map(|c| Path2d::new_with_path_string(&c.d).ok()).collect();
        self.routes =
            scene.routes.iter().map(|r| Path2d::new_with_path_string(&r.d).ok()).collect();
    }
}

const MAX_CACHED_MAPS: usize = 8;

thread_local! {
    static PATH_CACHE: RefCell<HashMap<String, WorldPathCache>> = RefCell::new(HashMap::new());
    static SEA_DASH_ARRAY: js_sys::Array = {
        let arr = js_sys::Array::new();
        arr.push(&4.0.into());
        arr.push(&3.0.into());
        arr
    };
}

fn is_light_document_theme() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    if let Some(root) = doc.document_element() {
        if let Some(t) = root.get_attribute("data-theme") {
            return t == "light";
        }
        if root.get_attribute("class").is_some_and(|c| c.split_whitespace().any(|w| w == "dark")) {
            return false;
        }
    }
    false
}

fn resolve_css_color<'a>(color: &'a str, light_mode: bool) -> Cow<'a, str> {
    if let Some(inner) = color.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        let var_name = inner.split(',').next().map(str::trim).unwrap_or(inner);
        if let Some(win) = web_sys::window()
            && let Some(root) = win.document().and_then(|d| d.document_element())
            && let Ok(Some(style)) = win.get_computed_style(&root)
            && let Ok(val) = style.get_property_value(var_name)
        {
            let trimmed = val.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("var(") {
                return Cow::Owned(trimmed.to_owned());
            }
        }
        let fallback = if color.contains("ocean") {
            if light_mode { "#e0f2fe" } else { "#0b1220" }
        } else if color.contains("land-stroke") {
            if light_mode { "#94a3b8" } else { "#475569" }
        } else if light_mode {
            "#f1f5f9"
        } else {
            "#1e293b"
        };
        Cow::Borrowed(fallback)
    } else {
        Cow::Borrowed(color)
    }
}

fn draw_ocean_and_graticule(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    graticule_paths: &[Path2d],
    theme: MapTheme,
    light_mode: bool,
) {
    let w = scene.width;
    let h = scene.height;
    let (inner_raw, outer_raw) = theme.ocean_colors();
    let ocean_inner = resolve_css_color(inner_raw, light_mode);
    let ocean_outer = resolve_css_color(outer_raw, light_mode);

    if scene.projection == MapProjection::Globe {
        let (cx, cy, r) = (w * 0.5, h * 0.5, scene.globe_radius);
        if let Ok(atmo) = ctx.create_radial_gradient(cx, cy, r * 0.86, cx, cy, r + 4.0) {
            let _ = atmo.add_color_stop(0.0, "rgba(56,189,248,0)");
            let _ = atmo.add_color_stop(1.0, "rgba(96,165,250,0.26)");
            ctx.set_fill_style_canvas_gradient(&atmo);
            ctx.begin_path();
            let _ = ctx.arc(cx, cy, r + 4.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
        }
        ctx.begin_path();
        let _ = ctx.arc(cx, cy, r, 0.0, std::f64::consts::TAU);
        if let Ok(grad) =
            ctx.create_radial_gradient(w * 0.4, h * 0.36, 0.0, cx, cy, r.max(1.0) * 1.1)
        {
            let _ = grad.add_color_stop(0.0, &ocean_inner);
            let _ = grad.add_color_stop(1.0, &ocean_outer);
            ctx.set_fill_style_canvas_gradient(&grad);
        } else {
            ctx.set_fill_style_str(&ocean_inner);
        }
        ctx.fill();
        ctx.set_stroke_style_str("rgba(96,165,250,0.35)");
        ctx.set_line_width(1.4);
        ctx.stroke();
    } else {
        if let Ok(grad) = ctx.create_radial_gradient(w * 0.4, h * 0.36, 0.0, w * 0.5, h * 0.5, w) {
            let _ = grad.add_color_stop(0.0, &ocean_inner);
            let _ = grad.add_color_stop(1.0, &ocean_outer);
            ctx.set_fill_style_canvas_gradient(&grad);
        } else {
            ctx.set_fill_style_str(&ocean_inner);
        }
        ctx.fill_rect(0.0, 0.0, w, h);
    }

    ctx.save();
    ctx.set_stroke_style_str("rgba(148,163,184,0.24)");
    ctx.set_line_width(0.55);
    for path in graticule_paths {
        ctx.stroke_with_path(path);
    }
    ctx.restore();
}

fn draw_countries(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    country_paths: &[Option<Path2d>],
    theme: MapTheme,
    light_mode: bool,
    selected: Option<&str>,
    hovered: Option<&str>,
) {
    let base_stroke = resolve_css_color(theme.land_stroke(), light_mode);
    let mut fill_cache: HashMap<&'static str, String> = HashMap::new();
    for (country, maybe_path) in scene.countries.iter().zip(country_paths) {
        let Some(path) = maybe_path else { continue };
        let is_selected = selected == Some(country.name);
        let is_hovered = hovered == Some(country.name);
        ctx.save();
        if country.value.is_some() {
            ctx.set_global_alpha(0.36 + country.intensity * 0.60);
            ctx.set_fill_style_str("#6366f1");
        } else {
            ctx.set_global_alpha(1.0);
            let raw_fill = theme.country_fill(country.continent, country.index);
            let fill = fill_cache
                .entry(raw_fill)
                .or_insert_with(|| resolve_css_color(raw_fill, light_mode).into_owned());
            ctx.set_fill_style_str(fill);
        }
        ctx.fill_with_path_2d(path);
        ctx.set_global_alpha(1.0);
        if is_selected {
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(1.8);
        } else if is_hovered {
            ctx.set_stroke_style_str("#e2e8f0");
            ctx.set_line_width(1.2);
        } else {
            ctx.set_stroke_style_str(&base_stroke);
            ctx.set_line_width(0.55);
        }
        ctx.stroke_with_path(path);
        ctx.restore();
    }
}

fn draw_routes_markers_labels(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    route_paths: &[Option<Path2d>],
    light_mode: bool,
) {
    SEA_DASH_ARRAY.with(|dash| {
        for (route, maybe_path) in scene.routes.iter().zip(route_paths) {
            let Some(path) = maybe_path else { continue };
            ctx.save();
            ctx.set_stroke_style_str(&route.color);
            ctx.set_line_width(route.stroke_width);
            if route.mode == RouteMode::Sea {
                let _ = ctx.set_line_dash(dash);
            }
            ctx.stroke_with_path(path);
            ctx.set_fill_style_str(&route.color);
            for pt in [route.start, route.end] {
                if pt.visible {
                    ctx.begin_path();
                    let _ = ctx.arc(pt.x, pt.y, 3.6, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            }
            ctx.restore();
        }
    });

    for marker in &scene.markers {
        ctx.save();
        ctx.begin_path();
        let _ = ctx.arc(marker.x, marker.y, marker.radius, 0.0, std::f64::consts::TAU);
        ctx.set_fill_style_str(&marker.color);
        ctx.set_global_alpha(0.88);
        ctx.fill();
        ctx.set_global_alpha(1.0);
        ctx.set_stroke_style_str("#0f172a");
        ctx.set_line_width(1.2);
        ctx.stroke();
        ctx.restore();
    }

    if !scene.country_labels.is_empty() {
        ctx.save();
        ctx.set_font("600 10px ui-sans-serif, system-ui, sans-serif");
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_fill_style_str(if light_mode {
            "rgba(15,23,42,0.85)"
        } else {
            "rgba(241,245,249,0.85)"
        });
        for lbl in &scene.country_labels {
            let _ = ctx.fill_text(lbl.display_name, lbl.x, lbl.y);
        }
        ctx.restore();
    }
}

pub(super) fn draw_world_map_canvas(
    canvas_id: &str,
    scene: &Rc<ProjectedWorldScene>,
    theme: MapTheme,
    selected_country: Option<&str>,
    hovered_country: Option<&str>,
) {
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(el) = doc.get_element_by_id(canvas_id) else { return };
    let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>() else { return };

    let dpr = win.device_pixel_ratio().clamp(1.0, 3.0);
    let target_w = (scene.width * dpr).round().max(1.0) as u32;
    let target_h = (scene.height * dpr).round().max(1.0) as u32;
    if canvas.width() != target_w {
        canvas.set_width(target_w);
    }
    if canvas.height() != target_h {
        canvas.set_height(target_h);
    }
    let Ok(Some(raw_ctx)) = canvas.get_context("2d") else { return };
    let Ok(ctx) = raw_ctx.dyn_into::<CanvasRenderingContext2d>() else { return };
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0).ok();
    ctx.clear_rect(0.0, 0.0, f64::from(target_w), f64::from(target_h));
    let _ = ctx.scale(dpr, dpr);

    let light_mode = is_light_document_theme();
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
        draw_ocean_and_graticule(&ctx, scene, &cache.graticule, theme, light_mode);
        draw_countries(
            &ctx,
            scene,
            &cache.countries,
            theme,
            light_mode,
            selected_country,
            hovered_country,
        );
        draw_routes_markers_labels(&ctx, scene, &cache.routes, light_mode);
    });
}

pub(super) fn use_world_map_canvas_effect(ctx: WorldMapContext, is_canvas: bool) {
    let theme_tick = use_signal(|| 0u32);
    let _guard = use_hook(move || Rc::new(crate::chart::theme_bus::subscribe(theme_tick)));
    use_effect(move || {
        let _ = *theme_tick.read();
        if !is_canvas {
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
        draw_world_map_canvas(&cid, &sc, theme, sel.as_deref(), hov.as_deref());
    });
}
