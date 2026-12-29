//! Theme resolution, CSS custom-property caching, and sparse `Path2dCache` for `Canvas2D`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use adoreka_charts_core::{Paint, SceneIr, SceneOp};

use crate::chart::color::{mix_color_with_alpha, pick_contrasting_surface_color};

fn resolve_css_color(raw: &str, style: Option<&web_sys::CssStyleDeclaration>) -> String {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        let mut parts = inner.splitn(2, ',');
        let var_name = parts.next().unwrap_or("").trim();
        let fallback = parts.next().map_or("", str::trim);
        if let Some(st) = style
            && let Ok(val) = st.get_property_value(var_name)
        {
            let v = val.trim();
            if !v.is_empty() {
                return v.to_string();
            }
        }
        if !fallback.is_empty() {
            return resolve_css_color(fallback, style);
        }
    }
    trimmed.to_string()
}

pub(super) fn color_with_alpha(color: &str, alpha: f64, theme: &ResolvedTheme) -> String {
    let trimmed = color.trim();
    let resolved = if trimmed.starts_with("var(") {
        theme.var_cache.get(trimmed).map_or(trimmed, String::as_str)
    } else {
        trimmed
    };
    mix_color_with_alpha(resolved, alpha)
}

pub(super) struct ResolvedTheme {
    pub(super) tick: u32,
    pub(super) fg_color: String,
    pub(super) surface_color: String,
    pub(super) grid_color: String,
    pub(super) grid_strong_color: String,
    pub(super) candle_up: String,
    pub(super) candle_down: String,
    pub(super) kpi_font: String,
    pub(super) val_font: String,
    pub(super) axis_font: String,
    var_cache: HashMap<String, String>,
    var_cache_scene: Option<Weak<SceneIr>>,
}

impl ResolvedTheme {
    pub(super) fn from_style(style: Option<&web_sys::CssStyleDeclaration>, tick: u32) -> Self {
        let read_opt = |name: &str| -> Option<String> {
            style
                .and_then(|st| st.get_property_value(name).ok())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let read_or_pair = |primary: &str, legacy: &str, def: &str| {
            read_opt(primary).or_else(|| read_opt(legacy)).unwrap_or_else(|| def.to_string())
        };
        let fg_color = read_opt("color").unwrap_or_else(|| "#e4e4e7".to_string());
        let font_family =
            read_opt("font-family").unwrap_or_else(|| "system-ui, sans-serif".to_string());
        let explicit_surface = read_opt("--kit-surface").or_else(|| read_opt("--dx-chart-surface"));
        let bg_color = read_opt("background-color");
        let surface_color = pick_contrasting_surface_color(
            explicit_surface.as_deref(),
            bg_color.as_deref(),
            &fg_color,
        );
        let grid_color =
            read_or_pair("--kit-chart-grid", "--dx-chart-grid", "rgba(113, 113, 122, 0.14)");
        let grid_strong_color = read_or_pair(
            "--kit-chart-grid-strong",
            "--dx-chart-grid-strong",
            "rgba(113, 113, 122, 0.26)",
        );
        Self {
            tick,
            fg_color,
            surface_color,
            grid_color,
            grid_strong_color,
            candle_up: read_or_pair("--kit-chart-candle-up", "--dx-chart-candle-up", "#22c55e"),
            candle_down: read_or_pair(
                "--kit-chart-candle-down",
                "--dx-chart-candle-down",
                "#f43f5e",
            ),
            kpi_font: format!("700 24px {font_family}"),
            val_font: format!("600 11px {font_family}"),
            axis_font: format!("500 10.5px {font_family}"),
            var_cache: HashMap::new(),
            var_cache_scene: None,
        }
    }

    pub(super) fn populate_var_cache(
        &mut self,
        scene: &Rc<SceneIr>,
        existing_style: Option<&web_sys::CssStyleDeclaration>,
        window: &web_sys::Window,
        style_el: &web_sys::Element,
    ) {
        let weak = Rc::downgrade(scene);
        if self.var_cache_scene.as_ref().is_some_and(|prev| Weak::ptr_eq(prev, &weak)) {
            return;
        }
        let mut missing: Vec<String> = Vec::new();
        let mut check = |raw: &str| {
            let t = raw.trim();
            if t.starts_with("var(")
                && !self.var_cache.contains_key(t)
                && !missing.iter().any(|m| m == t)
            {
                missing.push(t.to_string());
            }
        };
        for g in &scene.gradients {
            check(&g.color);
        }
        for op in &scene.ops {
            match op {
                SceneOp::Line { stroke: Paint::Color(c), .. } => check(c),
                SceneOp::Path { fill, stroke, .. } | SceneOp::Circle { fill, stroke, .. } => {
                    if let Paint::Color(c) = fill {
                        check(c);
                    }
                    if let Paint::Color(c) = stroke {
                        check(c);
                    }
                }
                _ => {}
            }
        }
        if missing.is_empty() {
            self.var_cache_scene = Some(weak);
            return;
        }
        let owned_style;
        let st_ref = if let Some(st) = existing_style {
            Some(st)
        } else {
            owned_style = window.get_computed_style(style_el).ok().flatten();
            owned_style.as_ref()
        };
        for raw in missing {
            let resolved = resolve_css_color(&raw, st_ref);
            self.var_cache.insert(raw, resolved);
        }
        self.var_cache_scene = Some(weak);
    }
}

pub(super) fn resolve_canvas_paint<'a>(
    paint: &'a Paint,
    theme: &'a ResolvedTheme,
) -> Option<(Cow<'a, str>, f64)> {
    match paint {
        Paint::Grid => Some((Cow::Borrowed(&theme.grid_color), 1.0)),
        Paint::GridStrong => Some((Cow::Borrowed(&theme.grid_strong_color), 1.0)),
        Paint::Surface => Some((Cow::Borrowed(&theme.surface_color), 1.0)),
        Paint::CandleUp => Some((Cow::Borrowed(&theme.candle_up), 1.0)),
        Paint::CandleDown => Some((Cow::Borrowed(&theme.candle_down), 1.0)),
        Paint::Color(c) => {
            let trimmed = c.trim();
            if trimmed.starts_with("var(") {
                let resolved = theme.var_cache.get(trimmed).map_or(trimmed, String::as_str);
                Some((Cow::Borrowed(resolved), 1.0))
            } else {
                Some((Cow::Borrowed(c.as_ref()), 1.0))
            }
        }
        Paint::None | Paint::Gradient(_) | _ => None,
    }
}

/// Per-`chart::Canvas` sparse cache of parsed `web_sys::Path2d` objects and resolved CSS theme,
/// keyed by a `Weak<SceneIr>` pointer (preventing ABA heap-address reuse) so theme toggles,
/// selection dimming, and scatter plots avoid unnecessary allocations and path re-parsing.
#[derive(Default)]
pub(crate) struct Path2dCache {
    scene_ref: Option<Weak<SceneIr>>,
    draw_hits: u32,
    pub(super) paths: HashMap<usize, web_sys::Path2d>,
    pub(super) theme: Option<ResolvedTheme>,
}

impl Path2dCache {
    /// Lazily populates `Path2d` objects only on the 2nd draw of the same `Rc<SceneIr>`.
    /// Live-streaming ticks replace `SceneIr` every frame (`draw_hits == 0`), so skipping
    /// eager `HashMap` construction eliminates 0%-hit-rate allocation churn during streaming.
    pub(super) fn sync_for_scene(&mut self, scene: &Rc<SceneIr>) {
        let weak = Rc::downgrade(scene);
        if self.scene_ref.as_ref().is_some_and(|prev| Weak::ptr_eq(prev, &weak)) {
            self.draw_hits = self.draw_hits.saturating_add(1);
            if self.draw_hits == 1 && self.paths.is_empty() {
                for (idx, op) in scene.ops.iter().enumerate() {
                    if let SceneOp::Path { d, .. } = op
                        && !d.is_empty()
                        && let Ok(p2d) = web_sys::Path2d::new_with_path_string(d)
                    {
                        self.paths.insert(idx, p2d);
                    }
                }
            }
            return;
        }
        self.scene_ref = Some(weak);
        self.draw_hits = 0;
        self.paths.clear();
    }
}

thread_local! {
    static DASH_ARRAYS: (js_sys::Array, js_sys::Array) = {
        let dash_val = wasm_bindgen::JsValue::from_f64(3.0);
        (js_sys::Array::of2(&dash_val, &dash_val), js_sys::Array::new())
    };
}

/// Dirty-checked `Canvas2D` paint state to skip redundant JS setters across draw ops.
pub(super) struct PaintState {
    alpha: f64,
    dashed: Option<bool>,
    line_w: f64,
    pub(super) font: u8, // 1=kpi, 2=val, 3=axis
    pub(super) fill: String,
    pub(super) stroke: String,
}

impl PaintState {
    pub(super) fn new() -> Self {
        Self {
            alpha: 1.0,
            dashed: None,
            line_w: -1.0,
            font: 0,
            fill: String::new(),
            stroke: String::new(),
        }
    }

    pub(super) fn reset(&mut self) {
        self.alpha = -1.0;
        self.dashed = None;
        self.line_w = -1.0;
        self.font = 0;
        self.fill.clear();
        self.stroke.clear();
    }

    pub(super) fn set_alpha(&mut self, ctx: &web_sys::CanvasRenderingContext2d, target: f64) {
        if (self.alpha - target).abs() > 1e-4 {
            ctx.set_global_alpha(target);
            self.alpha = target;
        }
    }

    pub(super) fn set_fill(&mut self, ctx: &web_sys::CanvasRenderingContext2d, col: &str) {
        if self.fill != col {
            ctx.set_fill_style_str(col);
            self.fill.clear();
            self.fill.push_str(col);
        }
    }

    pub(super) fn set_stroke(
        &mut self,
        ctx: &web_sys::CanvasRenderingContext2d,
        col: &str,
        width: f64,
    ) {
        if self.stroke != col {
            ctx.set_stroke_style_str(col);
            self.stroke.clear();
            self.stroke.push_str(col);
        }
        if (self.line_w - width).abs() > 1e-4 {
            ctx.set_line_width(width);
            self.line_w = width;
        }
    }

    pub(super) fn set_dashed(&mut self, ctx: &web_sys::CanvasRenderingContext2d, dashed: bool) {
        if self.dashed != Some(dashed) {
            DASH_ARRAYS.with(|(on, off)| {
                let _ = ctx.set_line_dash(if dashed { on } else { off });
            });
            self.dashed = Some(dashed);
        }
    }
}
