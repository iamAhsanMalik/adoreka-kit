//! `SceneIr` draw pass onto a `web_sys::CanvasRenderingContext2d` with dirty state tracking.

use std::collections::HashMap;
use std::rc::Rc;

use adoreka_charts_core::{Paint, SceneIr, SceneOp, TextAlign, TextKind};
use wasm_bindgen::JsCast;

use crate::viewbox::ViewBoxTransform;

use super::theme::{
    PaintState, Path2dCache, ResolvedTheme, color_with_alpha, resolve_canvas_paint,
};

#[inline]
fn is_clipped_mark(op: &SceneOp) -> bool {
    match op {
        SceneOp::Path { fill, stroke, .. } => {
            !(fill.is_grid() || (matches!(fill, Paint::None) && stroke.is_grid()))
        }
        other => other.is_clipped_mark(),
    }
}

/// Typed options bundle for rendering a compiled [`SceneIr`] onto a `HtmlCanvasElement`.
pub(super) struct CanvasDrawOptions<'a> {
    pub(super) window: &'a web_sys::Window,
    pub(super) canvas: &'a web_sys::HtmlCanvasElement,
    pub(super) style_el: &'a web_sys::Element,
    pub(super) scene: &'a Rc<SceneIr>,
    pub(super) dpr: f64,
    pub(super) theme_tick: u32,
    pub(super) fill_background: bool,
    pub(super) dim_marks: bool,
    pub(super) client_size: Option<(i32, i32)>,
    pub(super) path_cache: Option<&'a mut Path2dCache>,
}

struct DrawPass<'a> {
    ctx: &'a web_sys::CanvasRenderingContext2d,
    theme: &'a ResolvedTheme,
    gradients: &'a HashMap<&'a str, web_sys::CanvasGradient>,
    cached_paths: Option<&'a HashMap<usize, web_sys::Path2d>>,
    state: PaintState,
}

impl DrawPass<'_> {
    fn draw_path(
        &mut self,
        p2d: &web_sys::Path2d,
        fill: &Paint,
        fill_opacity: f64,
        stroke: &Paint,
        stroke_width: f64,
        op_dim: f64,
    ) {
        self.state.set_dashed(self.ctx, false);
        match fill {
            Paint::Gradient(id) => {
                if let Some(cg) = self.gradients.get(id.as_ref()) {
                    self.state.set_alpha(self.ctx, (fill_opacity * op_dim).clamp(0.0, 1.0));
                    self.ctx.set_fill_style_canvas_gradient(cg);
                    self.state.fill.clear();
                    self.ctx.fill_with_path_2d(p2d);
                }
            }
            other => {
                if let Some((col, base_a)) = resolve_canvas_paint(other, self.theme) {
                    let eff_base =
                        if other.is_grid() && fill_opacity < 0.999 { 1.0 } else { base_a };
                    self.state
                        .set_alpha(self.ctx, (eff_base * fill_opacity * op_dim).clamp(0.0, 1.0));
                    self.state.set_fill(self.ctx, col.as_ref());
                    self.ctx.fill_with_path_2d(p2d);
                }
            }
        }
        if stroke_width > 0.0
            && let Some((col, base_a)) = resolve_canvas_paint(stroke, self.theme)
        {
            self.state.set_alpha(self.ctx, (base_a * op_dim).clamp(0.0, 1.0));
            self.state.set_stroke(self.ctx, col.as_ref(), stroke_width);
            self.ctx.stroke_with_path(p2d);
        }
    }

    fn draw_op(&mut self, op_idx: usize, op: &SceneOp, op_dim: f64) {
        match op {
            SceneOp::Line { x1, y1, x2, y2, stroke, stroke_width, dashed } => {
                if !x1.is_finite()
                    || !y1.is_finite()
                    || !x2.is_finite()
                    || !y2.is_finite()
                    || !stroke_width.is_finite()
                {
                    return;
                }
                if let Some((col, base_a)) = resolve_canvas_paint(stroke, self.theme) {
                    self.state.set_alpha(self.ctx, (base_a * op_dim).clamp(0.0, 1.0));
                    self.state.set_stroke(self.ctx, col.as_ref(), *stroke_width);
                    self.state.set_dashed(self.ctx, *dashed);
                    self.ctx.begin_path();
                    self.ctx.move_to(*x1, *y1);
                    self.ctx.line_to(*x2, *y2);
                    self.ctx.stroke();
                }
            }
            SceneOp::Path { d, fill, fill_opacity, stroke, stroke_width } => {
                if d.is_empty() || !fill_opacity.is_finite() || !stroke_width.is_finite() {
                    return;
                }
                let cached = self.cached_paths.and_then(|p| p.get(&op_idx).cloned());
                let Some(p2d) = cached.or_else(|| web_sys::Path2d::new_with_path_string(d).ok())
                else {
                    return;
                };
                self.draw_path(&p2d, fill, *fill_opacity, stroke, *stroke_width, op_dim);
            }
            SceneOp::Circle { cx, cy, r, fill, fill_opacity, stroke, stroke_width } => {
                if !cx.is_finite()
                    || !cy.is_finite()
                    || !r.is_finite()
                    || !fill_opacity.is_finite()
                    || !stroke_width.is_finite()
                    || *r <= 0.0
                {
                    return;
                }
                self.state.set_dashed(self.ctx, false);
                self.ctx.begin_path();
                let _ = self.ctx.arc(*cx, *cy, *r, 0.0, std::f64::consts::TAU);
                match fill {
                    Paint::Gradient(id) => {
                        if let Some(cg) = self.gradients.get(id.as_ref()) {
                            self.state
                                .set_alpha(self.ctx, (*fill_opacity * op_dim).clamp(0.0, 1.0));
                            self.ctx.set_fill_style_canvas_gradient(cg);
                            self.state.fill.clear();
                            self.ctx.fill();
                        }
                    }
                    other => {
                        if let Some((col, base_a)) = resolve_canvas_paint(other, self.theme) {
                            self.state.set_alpha(
                                self.ctx,
                                (base_a * *fill_opacity * op_dim).clamp(0.0, 1.0),
                            );
                            self.state.set_fill(self.ctx, col.as_ref());
                            self.ctx.fill();
                        }
                    }
                }
                if *stroke_width > 0.0 {
                    match stroke {
                        Paint::Gradient(id) => {
                            if let Some(cg) = self.gradients.get(id.as_ref()) {
                                self.state.set_alpha(self.ctx, op_dim.clamp(0.0, 1.0));
                                self.ctx.set_stroke_style_canvas_gradient(cg);
                                self.state.stroke.clear();
                                self.ctx.set_line_width(*stroke_width);
                                self.ctx.stroke();
                            }
                        }
                        other => {
                            if let Some((col, base_a)) = resolve_canvas_paint(other, self.theme) {
                                self.state.set_alpha(self.ctx, (base_a * op_dim).clamp(0.0, 1.0));
                                self.state.set_stroke(self.ctx, col.as_ref(), *stroke_width);
                                self.ctx.stroke();
                            }
                        }
                    }
                }
            }
            SceneOp::Text { x, y, text, align, kind } => {
                if !x.is_finite() || !y.is_finite() {
                    return;
                }
                let (alpha, font_id, font_str) = match kind {
                    TextKind::Axis => (0.68, 3u8, self.theme.axis_font.as_str()),
                    TextKind::Kpi => (1.0, 1u8, self.theme.kpi_font.as_str()),
                    TextKind::Value | _ => (0.92, 2u8, self.theme.val_font.as_str()),
                };
                self.state.set_alpha(self.ctx, alpha);
                self.state.set_fill(self.ctx, &self.theme.fg_color);
                if self.state.font != font_id {
                    self.ctx.set_font(font_str);
                    self.state.font = font_id;
                }
                self.ctx.set_text_align(match align {
                    TextAlign::Middle => "center",
                    TextAlign::End => "right",
                    TextAlign::Start | _ => "left",
                });
                let _ = self.ctx.fill_text(text, *x, *y);
            }
            _ => {}
        }
    }
}

/// Shared pure-Rust `web-sys` `Canvas2D` renderer used by both live `chart::Canvas` and
/// offscreen `HiDPI` PNG export. Tracks dirty context state to skip redundant JS setters.
pub(super) fn draw_scene_to_canvas_el(opts: CanvasDrawOptions<'_>) {
    let CanvasDrawOptions {
        window,
        canvas,
        style_el,
        scene,
        dpr,
        theme_tick,
        fill_background,
        dim_marks,
        client_size,
        path_cache,
    } = opts;
    let (backing_w, backing_h, scale, tx, ty) =
        ViewBoxTransform::canvas_backing_transform(client_size, scene.width, scene.height, dpr);
    if canvas.width() != backing_w {
        canvas.set_width(backing_w);
    }
    if canvas.height() != backing_h {
        canvas.set_height(backing_h);
    }
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() else {
        return;
    };
    // Clear in backing-store pixel space so letterbox margins are always cleared too.
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.clear_rect(0.0, 0.0, f64::from(backing_w), f64::from(backing_h));

    let mut owned_theme: ResolvedTheme;
    let (theme, cached_paths): (&ResolvedTheme, Option<&HashMap<usize, web_sys::Path2d>>) =
        if let Some(cache) = path_cache {
            cache.sync_for_scene(scene);
            let theme_stale = cache.theme.as_ref().is_none_or(|t| t.tick != theme_tick);
            let computed =
                if theme_stale { window.get_computed_style(style_el).ok().flatten() } else { None };
            if theme_stale {
                cache.theme = Some(ResolvedTheme::from_style(computed.as_ref(), theme_tick));
            }
            let resolved = cache
                .theme
                .get_or_insert_with(|| ResolvedTheme::from_style(computed.as_ref(), theme_tick));
            resolved.populate_var_cache(scene, computed.as_ref(), window, style_el);
            (&*resolved, (!cache.paths.is_empty()).then_some(&cache.paths))
        } else {
            let computed = window.get_computed_style(style_el).ok().flatten();
            owned_theme = ResolvedTheme::from_style(computed.as_ref(), theme_tick);
            owned_theme.populate_var_cache(scene, computed.as_ref(), window, style_el);
            (&owned_theme, None)
        };

    if fill_background {
        ctx.set_global_alpha(1.0);
        ctx.set_fill_style_str(&theme.surface_color);
        ctx.fill_rect(0.0, 0.0, f64::from(backing_w), f64::from(backing_h));
    }
    let _ = ctx.set_transform(scale, 0.0, 0.0, scale, tx, ty);

    let mark_dim = if dim_marks { 0.52 } else { 1.0 };
    let mut gradients: HashMap<&str, web_sys::CanvasGradient> =
        HashMap::with_capacity(scene.gradients.len());
    let (grad_top, grad_bot) = if scene.plot_box.w > 0.0 && scene.plot_box.h > 0.0 {
        (scene.plot_box.y, (scene.plot_box.y + scene.plot_box.h).max(scene.plot_box.y + 1.0))
    } else {
        (0.0, scene.height.max(1.0))
    };
    for g in &scene.gradients {
        let cg = ctx.create_linear_gradient(0.0, grad_top, 0.0, grad_bot);
        let _ = cg.add_color_stop(0.0, &color_with_alpha(&g.color, g.top_opacity, theme));
        let _ = cg.add_color_stop(1.0, &color_with_alpha(&g.color, g.bot_opacity, theme));
        gradients.insert(g.id.as_str(), cg);
    }

    let mut clip_active = false;
    let mut pass = DrawPass {
        ctx: &ctx,
        theme,
        gradients: &gradients,
        cached_paths,
        state: PaintState::new(),
    };
    for (op_idx, op) in scene.ops.iter().enumerate() {
        let is_mark = is_clipped_mark(op);
        let need_clip = scene.clip_marks && is_mark;
        if need_clip && !clip_active {
            ctx.save();
            ctx.begin_path();
            ctx.rect(scene.plot_box.x, scene.plot_box.y, scene.plot_box.w, scene.plot_box.h);
            ctx.clip();
            clip_active = true;
        } else if !need_clip && clip_active {
            ctx.restore();
            clip_active = false;
            pass.state.reset();
        }
        pass.draw_op(op_idx, op, if is_mark { mark_dim } else { 1.0 });
    }
    if clip_active {
        ctx.restore();
    }
    ctx.set_global_alpha(1.0);
}
