//! Layer drawing helpers for the `wasm32` HTML5 `Canvas2D` `WorldMap` renderer.

use std::collections::HashMap;

use adoreka_charts_core::world_map::{MapProjection, MapTheme, ProjectedWorldScene, RouteMode};
use web_sys::{CanvasRenderingContext2d, Element, Path2d};

use super::super::style::{
    CHOROPLETH_FILL_VAR, CHOROPLETH_NEGATIVE_OPACITY, CHOROPLETH_NEGATIVE_VAR, CountryFillKind,
    choropleth_opacity, country_fill_kind, country_label_font_size,
};
use super::canvas2d_theme::{resolve_css_color, resolve_label_colors};

thread_local! {
    static SEA_DASH_ARRAY: js_sys::Array = make_dash(4.0, 3.0);
    static SEA_ANIM_DASH_ARRAY: js_sys::Array = make_dash(5.0, 4.0);
    static AIR_ANIM_DASH_ARRAY: js_sys::Array = make_dash(8.0, 5.0);
}

fn make_dash(a: f64, b: f64) -> js_sys::Array {
    let arr = js_sys::Array::new();
    arr.push(&a.into());
    arr.push(&b.into());
    arr
}

pub(super) fn draw_ocean_and_graticule(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    graticule_paths: &[Path2d],
    theme: MapTheme,
    anchor: &Element,
    light_mode: bool,
) {
    let (w, h) = (scene.width, scene.height);
    let (inner_raw, outer_raw) = theme.ocean_colors();
    let ocean_inner = resolve_css_color(inner_raw, Some(anchor), light_mode);
    let ocean_outer = resolve_css_color(outer_raw, Some(anchor), light_mode);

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

pub(super) fn draw_countries(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    country_paths: &[Option<Path2d>],
    theme: MapTheme,
    anchor: &Element,
    light_mode: bool,
    selected: Option<&str>,
) {
    let base_stroke = resolve_css_color(theme.land_stroke(), Some(anchor), light_mode);
    let accent_fill = resolve_css_color(CHOROPLETH_FILL_VAR, Some(anchor), light_mode);
    let neg_fill = resolve_css_color(CHOROPLETH_NEGATIVE_VAR, Some(anchor), light_mode);
    let mut fill_cache: HashMap<&'static str, String> = HashMap::new();
    for (country, maybe_path) in scene.countries.iter().zip(country_paths) {
        let Some(path) = maybe_path else { continue };
        let is_selected = selected == Some(country.name);
        ctx.save();
        match country_fill_kind(country.value, country.intensity) {
            CountryFillKind::Positive { intensity } => {
                ctx.set_global_alpha(choropleth_opacity(intensity));
                ctx.set_fill_style_str(&accent_fill);
            }
            CountryFillKind::Negative => {
                ctx.set_global_alpha(CHOROPLETH_NEGATIVE_OPACITY);
                ctx.set_fill_style_str(&neg_fill);
            }
            CountryFillKind::Zero | CountryFillKind::Base => {
                ctx.set_global_alpha(1.0);
                let raw_fill = theme.country_fill(country.continent, country.index);
                let fill = fill_cache.entry(raw_fill).or_insert_with(|| {
                    resolve_css_color(raw_fill, Some(anchor), light_mode).into_owned()
                });
                ctx.set_fill_style_str(fill);
            }
        }
        ctx.fill_with_path_2d(path);
        ctx.set_global_alpha(1.0);
        if is_selected {
            ctx.set_stroke_style_str("#38bdf8");
            ctx.set_line_width(1.8);
        } else {
            ctx.set_stroke_style_str(&base_stroke);
            ctx.set_line_width(0.55);
        }
        ctx.stroke_with_path(path);
        ctx.restore();
    }
}

pub(super) fn draw_routes_and_markers(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    route_paths: &[Option<Path2d>],
    is_light_map: bool,
    anim_phase: f64,
) {
    let dash_offset = -anim_phase * (26.0 / 2.4);
    for (route, maybe_path) in scene.routes.iter().zip(route_paths) {
        let Some(path) = maybe_path else { continue };
        ctx.save();
        ctx.set_stroke_style_str(&route.color);
        ctx.set_line_width(route.stroke_width);
        ctx.set_line_cap("round");
        if route.animated {
            let slot = if route.mode == RouteMode::Sea {
                &SEA_ANIM_DASH_ARRAY
            } else {
                &AIR_ANIM_DASH_ARRAY
            };
            slot.with(|dash| {
                let _ = ctx.set_line_dash(dash);
            });
            ctx.set_line_dash_offset(dash_offset);
        } else if route.mode == RouteMode::Sea {
            SEA_DASH_ARRAY.with(|dash| {
                let _ = ctx.set_line_dash(dash);
            });
        }
        ctx.stroke_with_path(path);
        ctx.set_line_dash_offset(0.0);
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

    let marker_stroke = if is_light_map { "#ffffff" } else { "#0f172a" };
    let pulse_t = (anim_phase / 2.2).fract();
    for marker in &scene.markers {
        ctx.save();
        if marker.pulse {
            ctx.begin_path();
            let ring_r = marker.radius * (1.0 + pulse_t * 1.35);
            let _ = ctx.arc(marker.x, marker.y, ring_r, 0.0, std::f64::consts::TAU);
            ctx.set_stroke_style_str(&marker.color);
            ctx.set_global_alpha((1.0 - pulse_t) * 0.75);
            ctx.set_line_width(1.6);
            ctx.stroke();
            ctx.set_global_alpha(1.0);
        }
        ctx.begin_path();
        let _ = ctx.arc(marker.x, marker.y, marker.radius, 0.0, std::f64::consts::TAU);
        ctx.set_fill_style_str(&marker.color);
        ctx.set_global_alpha(0.88);
        ctx.fill();
        ctx.set_global_alpha(1.0);
        ctx.set_stroke_style_str(marker_stroke);
        ctx.set_line_width(1.2);
        ctx.stroke();
        ctx.restore();
    }
}

pub(super) fn draw_country_labels(
    ctx: &CanvasRenderingContext2d,
    scene: &ProjectedWorldScene,
    theme: MapTheme,
    anchor: &Element,
    light_mode: bool,
) {
    if scene.country_labels.is_empty() {
        return;
    }
    let (label_fg, label_halo) = resolve_label_colors(theme, Some(anchor), light_mode);
    ctx.save();
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    ctx.set_line_join("round");
    ctx.set_line_width(2.6);
    ctx.set_stroke_style_str(&label_halo);
    ctx.set_fill_style_str(&label_fg);
    let mut last_tier = u8::MAX;
    for lbl in &scene.country_labels {
        if lbl.tier != last_tier {
            last_tier = lbl.tier;
            let sz = country_label_font_size(lbl.tier);
            ctx.set_font(&format!("600 {sz}px ui-sans-serif, system-ui, sans-serif"));
        }
        let _ = ctx.stroke_text(lbl.display_name, lbl.x, lbl.y);
        let _ = ctx.fill_text(lbl.display_name, lbl.x, lbl.y);
    }
    ctx.restore();
}
