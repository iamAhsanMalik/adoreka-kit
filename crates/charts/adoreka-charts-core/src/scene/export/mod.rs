//! Standalone pure-Rust SVG and RFC-4180 CSV export for any compiled [`SceneIr`].
//! Works identically on Web, Desktop, CLI, and SSR with zero DOM dependency.

mod csv;
#[cfg(test)]
mod tests;

use crate::math::push_f64_2;

use super::ir::{Paint, SceneIr, SceneOp, TextKind, resolve_standalone_color};

pub use csv::to_csv_string;

const DEFAULT_SVG_FONT_FAMILY: &str = "ui-sans-serif, system-ui, -apple-system, sans-serif";
const DEFAULT_SVG_TEXT_COLOR: &str = "#18181b";

#[inline]
fn push_xml_escaped(out: &mut String, input: &str) {
    let bytes = input.as_bytes();
    let mut last = 0;
    for (i, &b) in bytes.iter().enumerate() {
        let esc = match b {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            b'\'' => "&apos;",
            0x00..=0x08 | 0x0b | 0x0c | 0x0e..=0x1f => "",
            _ => continue,
        };
        if last < i {
            out.push_str(&input[last..i]);
        }
        out.push_str(esc);
        last = i + 1;
    }
    if last < bytes.len() {
        out.push_str(&input[last..]);
    }
}

#[inline]
fn normalize_gradient_id<'a>(id: &'a str, id_prefix: &str) -> &'a str {
    let stripped = if id_prefix.is_empty() {
        None
    } else {
        id.strip_prefix(id_prefix)
            .and_then(|rest| rest.strip_prefix('-'))
            .filter(|rest| !rest.is_empty())
    };
    stripped.or_else(|| id.strip_prefix("dx-").filter(|rest| !rest.is_empty())).unwrap_or(id)
}

#[inline]
fn push_scoped_id(out: &mut String, id_prefix: &str, raw_id: &str) {
    push_xml_escaped(out, id_prefix);
    out.push('-');
    push_xml_escaped(out, normalize_gradient_id(raw_id, id_prefix));
}

#[inline]
fn push_prefixed_paint(out: &mut String, paint: &Paint, id_prefix: &str) {
    match paint {
        Paint::Gradient(id) => {
            out.push_str("url(#");
            push_scoped_id(out, id_prefix, id);
            out.push(')');
        }
        other => push_xml_escaped(out, other.as_standalone_svg().as_ref()),
    }
}

/// Serializes a compiled [`SceneIr`] into a standalone XML SVG string using `"dx"` as the ID
/// prefix for clip-paths and gradients.
#[must_use]
pub fn to_svg_string(scene: &SceneIr) -> String {
    to_svg_string_with_prefix(scene, "dx")
}

// Cohesive rendering/layout routine migrated from adoreka-charts v0.1.0.
#[allow(clippy::too_many_lines)]
/// Serializes a compiled [`SceneIr`] into a standalone XML SVG string, scoping `<clipPath>` and
/// `<linearGradient>` IDs with `id_prefix` so multiple inline SVGs never collide in one DOM.
/// Streams directly into a single output buffer with fixed-point `f64` formatting.
#[must_use]
pub fn to_svg_string_with_prefix(scene: &SceneIr, id_prefix: &str) -> String {
    let width = if scene.width.is_finite() { scene.width.max(0.0) } else { 0.0 };
    let height = if scene.height.is_finite() { scene.height.max(0.0) } else { 0.0 };

    let mut out = String::with_capacity(scene.ops.len() * 96 + 256);
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 ");
    push_f64_2(&mut out, width);
    out.push(' ');
    push_f64_2(&mut out, height);
    out.push_str("\" width=\"");
    push_f64_2(&mut out, width);
    out.push_str("\" height=\"");
    push_f64_2(&mut out, height);
    out.push_str("\" font-family=\"");
    out.push_str(DEFAULT_SVG_FONT_FAMILY);
    out.push_str("\">");

    let plot_box_valid = scene.plot_box.x.is_finite()
        && scene.plot_box.y.is_finite()
        && scene.plot_box.w.is_finite()
        && scene.plot_box.h.is_finite();
    let emit_clip = scene.clip_marks && plot_box_valid;

    if !scene.gradients.is_empty() || emit_clip {
        out.push_str("<defs>");
        if emit_clip {
            out.push_str("<clipPath id=\"");
            push_xml_escaped(&mut out, id_prefix);
            out.push_str("-plot-clip\"><rect x=\"");
            push_f64_2(&mut out, scene.plot_box.x);
            out.push_str("\" y=\"");
            push_f64_2(&mut out, scene.plot_box.y);
            out.push_str("\" width=\"");
            push_f64_2(&mut out, scene.plot_box.w.max(0.0));
            out.push_str("\" height=\"");
            push_f64_2(&mut out, scene.plot_box.h.max(0.0));
            out.push_str("\"/></clipPath>");
        }
        for g in &scene.gradients {
            let top_op = if g.top_opacity.is_finite() { g.top_opacity } else { 0.0 };
            let bot_op = if g.bot_opacity.is_finite() { g.bot_opacity } else { 0.0 };
            let stop_color = resolve_standalone_color(&g.color);
            out.push_str("<linearGradient id=\"");
            push_scoped_id(&mut out, id_prefix, &g.id);
            out.push_str(
                "\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0%\" stop-color=\"",
            );
            push_xml_escaped(&mut out, stop_color);
            out.push_str("\" stop-opacity=\"");
            push_f64_2(&mut out, top_op);
            out.push_str("\"/><stop offset=\"100%\" stop-color=\"");
            push_xml_escaped(&mut out, stop_color);
            out.push_str("\" stop-opacity=\"");
            push_f64_2(&mut out, bot_op);
            out.push_str("\"/></linearGradient>");
        }
        out.push_str("</defs>");
    }

    let push_clip = |buf: &mut String, active: bool| {
        if active {
            buf.push_str(" clip-path=\"url(#");
            push_xml_escaped(buf, id_prefix);
            buf.push_str("-plot-clip)\"");
        }
    };

    for op in &scene.ops {
        let clipped = emit_clip && op.is_clipped_mark();
        match op {
            SceneOp::Line { x1, y1, x2, y2, stroke, stroke_width, dashed } => {
                if !x1.is_finite()
                    || !y1.is_finite()
                    || !x2.is_finite()
                    || !y2.is_finite()
                    || !stroke_width.is_finite()
                {
                    continue;
                }
                out.push_str("<line x1=\"");
                push_f64_2(&mut out, *x1);
                out.push_str("\" y1=\"");
                push_f64_2(&mut out, *y1);
                out.push_str("\" x2=\"");
                push_f64_2(&mut out, *x2);
                out.push_str("\" y2=\"");
                push_f64_2(&mut out, *y2);
                out.push_str("\" stroke=\"");
                push_prefixed_paint(&mut out, stroke, id_prefix);
                out.push_str("\" stroke-opacity=\"");
                out.push_str(stroke.stroke_opacity());
                out.push_str("\" stroke-width=\"");
                push_f64_2(&mut out, *stroke_width);
                out.push('"');
                if *dashed {
                    out.push_str(" stroke-dasharray=\"3 3\"");
                }
                push_clip(&mut out, clipped);
                out.push_str("/>");
            }
            SceneOp::Path { d, fill, fill_opacity, stroke, stroke_width } => {
                if d.is_empty() || !fill_opacity.is_finite() || !stroke_width.is_finite() {
                    continue;
                }
                out.push_str("<path d=\"");
                push_xml_escaped(&mut out, d);
                out.push_str("\" fill=\"");
                push_prefixed_paint(&mut out, fill, id_prefix);
                out.push_str("\" fill-opacity=\"");
                push_f64_2(&mut out, *fill_opacity);
                out.push_str("\" stroke=\"");
                push_prefixed_paint(&mut out, stroke, id_prefix);
                out.push('"');
                let op_s = stroke.stroke_opacity();
                if op_s != "1" {
                    out.push_str(" stroke-opacity=\"");
                    out.push_str(op_s);
                    out.push('"');
                }
                out.push_str(" stroke-width=\"");
                push_f64_2(&mut out, *stroke_width);
                out.push('"');
                push_clip(&mut out, clipped);
                out.push_str("/>");
            }
            SceneOp::Circle { cx, cy, r, fill, fill_opacity, stroke, stroke_width } => {
                if !cx.is_finite()
                    || !cy.is_finite()
                    || !r.is_finite()
                    || !fill_opacity.is_finite()
                    || !stroke_width.is_finite()
                {
                    continue;
                }
                out.push_str("<circle cx=\"");
                push_f64_2(&mut out, *cx);
                out.push_str("\" cy=\"");
                push_f64_2(&mut out, *cy);
                out.push_str("\" r=\"");
                push_f64_2(&mut out, *r);
                out.push_str("\" fill=\"");
                push_prefixed_paint(&mut out, fill, id_prefix);
                out.push_str("\" fill-opacity=\"");
                push_f64_2(&mut out, *fill_opacity);
                out.push_str("\" stroke=\"");
                push_prefixed_paint(&mut out, stroke, id_prefix);
                out.push('"');
                let op_s = stroke.stroke_opacity();
                if op_s != "1" {
                    out.push_str(" stroke-opacity=\"");
                    out.push_str(op_s);
                    out.push('"');
                }
                out.push_str(" stroke-width=\"");
                push_f64_2(&mut out, *stroke_width);
                out.push('"');
                push_clip(&mut out, clipped);
                out.push_str("/>");
            }
            SceneOp::Text { x, y, text, align, kind } => {
                if !x.is_finite() || !y.is_finite() {
                    continue;
                }
                let (opacity, size, weight) = match kind {
                    TextKind::Axis => ("0.68", "10.5", "500"),
                    TextKind::Value => ("0.92", "11", "600"),
                    TextKind::Kpi => ("1.0", "24", "700"),
                };
                out.push_str("<text x=\"");
                push_f64_2(&mut out, *x);
                out.push_str("\" y=\"");
                push_f64_2(&mut out, *y);
                out.push_str("\" text-anchor=\"");
                out.push_str(align.svg_anchor());
                out.push_str("\" fill=\"");
                out.push_str(DEFAULT_SVG_TEXT_COLOR);
                out.push_str("\" fill-opacity=\"");
                out.push_str(opacity);
                out.push_str("\" font-size=\"");
                out.push_str(size);
                out.push_str("\" font-weight=\"");
                out.push_str(weight);
                out.push_str("\">");
                push_xml_escaped(&mut out, text);
                out.push_str("</text>");
            }
        }
    }

    out.push_str("</svg>");
    out
}
