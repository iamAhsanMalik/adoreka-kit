//! Horizontal bar mark, label, hit-bucket, and vertical reference-line emission.

use std::sync::Arc;

use crate::data::YAxisSide;
use crate::math::{rect_path, rounded_right_bar_path};

use super::super::super::{
    HitBucket, Paint, Scale, SceneConfig, SceneOp, TextAlign, TextKind, TooltipRow, VisibleSeries,
    format_opt,
};

pub(super) struct HBarMarkCtx<'a> {
    pub(super) series: &'a VisibleSeries<'a>,
    pub(super) n: usize,
    pub(super) w: f64,
    pub(super) pad_l: f64,
    pub(super) pad_t: f64,
    pub(super) plot_w: f64,
    pub(super) plot_h: f64,
    pub(super) zero_x: f64,
    pub(super) domain_min: f64,
    pub(super) is_log: bool,
    pub(super) x_scale: &'a Scale,
    pub(super) cfg: &'a SceneConfig,
}

pub(super) fn emit_horizontal_marks(
    m: &HBarMarkCtx<'_>,
    raw_idx_of: impl Fn(usize) -> usize,
    ops: &mut Vec<SceneOp>,
    hit_buckets: &mut Vec<HitBucket>,
) {
    let s = m.series;
    let row_h = m.plot_h / (m.n as f64);
    let bar_h = (row_h * 0.62).min(24.0);
    for k in 0..m.n {
        let i = raw_idx_of(k);
        let y = m.pad_t + (k as f64) * row_h + (row_h - bar_h) * 0.5;
        let raw_v = s.source.value_at(i);
        let val = if raw_v.is_finite() {
            if m.is_log { raw_v.max(m.domain_min) } else { raw_v }
        } else if m.is_log {
            m.domain_min
        } else {
            0.0
        };
        let x_val = m.x_scale.map(val);
        let col_arc: Arc<str> = match s.source.point_color(i) {
            Some(c) => Arc::from(c),
            None => Arc::clone(&s.color),
        };
        let label = s.source.label_str(i).into_owned();
        let short_lbl = if label.chars().count() > 18 {
            format!("{}…", label.chars().take(17).collect::<String>())
        } else {
            label.clone()
        };
        if m.cfg.show_axes {
            ops.push(SceneOp::Text {
                x: m.pad_l - 10.0,
                y: y + bar_h * 0.5 + 4.0,
                text: short_lbl,
                align: TextAlign::End,
                kind: TextKind::Axis,
            });
        }

        let (bar_d, tip_x) = if !raw_v.is_finite() {
            (String::new(), m.zero_x)
        } else if val >= 0.0 || m.is_log {
            let bw = (x_val - m.zero_x).max(0.0);
            (rounded_right_bar_path(m.zero_x, y, bw, bar_h, 5.0), m.zero_x + bw)
        } else {
            let bw = (m.zero_x - x_val).max(0.0);
            (rect_path(x_val, y, bw, y + bar_h), x_val)
        };
        if !bar_d.is_empty() {
            ops.push(SceneOp::Path {
                d: bar_d,
                fill: Paint::Color(Arc::clone(&col_arc)),
                fill_opacity: 1.0,
                stroke: Paint::None,
                stroke_width: 0.0,
            });
        }

        if m.cfg.show_labels && m.n <= 24 && raw_v.is_finite() {
            let formatted = format_opt(m.cfg.y_formatter.as_ref(), raw_v);
            if val >= 0.0 || m.is_log {
                let lx = (tip_x + 7.0).min(m.w - 8.0);
                ops.push(SceneOp::Text {
                    x: lx,
                    y: y + bar_h * 0.5 + 4.0,
                    text: formatted,
                    align: TextAlign::Start,
                    kind: TextKind::Value,
                });
            } else {
                let lx = (tip_x - 6.0).max(m.pad_l + 4.0);
                let align =
                    if tip_x - 6.0 >= m.pad_l + 4.0 { TextAlign::End } else { TextAlign::Start };
                ops.push(SceneOp::Text {
                    x: lx,
                    y: y + bar_h * 0.5 + 4.0,
                    text: formatted,
                    align,
                    kind: TextKind::Value,
                });
            }
        }

        hit_buckets.push(HitBucket {
            index: k,
            label,
            x: Some(tip_x),
            y: Some(y + bar_h * 0.5),
            in_r: None,
            out_r: None,
            start_deg: None,
            end_deg: None,
            primary_value: Some(if raw_v.is_finite() { raw_v } else { f64::NAN }),
            rows: vec![TooltipRow {
                name: Arc::clone(&s.name),
                color: col_arc,
                raw: if raw_v.is_finite() { raw_v } else { f64::NAN },
                value: (!raw_v.is_finite()).then(|| "—".to_string()),
                px: raw_v.is_finite().then_some(tip_x),
                py: raw_v.is_finite().then_some(y + bar_h * 0.5),
                y_axis: YAxisSide::Left,
            }],
        });
    }

    emit_horizontal_ref_lines(m, ops);
}

fn emit_horizontal_ref_lines(m: &HBarMarkCtx<'_>, ops: &mut Vec<SceneOp>) {
    for rl in &m.cfg.reference_lines {
        if !rl.value.is_finite() {
            continue;
        }
        let rx = m.x_scale.map(rl.value);
        if !rx.is_finite() || rx < m.pad_l - 1.0 || rx > m.pad_l + m.plot_w + 1.0 {
            continue;
        }
        let col = rl.color.as_deref().unwrap_or("#f59e0b");
        ops.push(SceneOp::Line {
            x1: rx,
            y1: m.pad_t,
            x2: rx,
            y2: m.pad_t + m.plot_h,
            stroke: Paint::color(col),
            stroke_width: 1.5,
            dashed: rl.dashed,
        });
        if let Some(ref lbl) = rl.label
            && !lbl.is_empty()
        {
            ops.push(SceneOp::Text {
                x: (rx - 4.0).max(m.pad_l + 4.0),
                y: m.pad_t + 12.0,
                text: lbl.clone(),
                align: TextAlign::End,
                kind: TextKind::Axis,
            });
        }
    }
}
