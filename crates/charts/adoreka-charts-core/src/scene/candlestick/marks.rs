//! Candlestick, OHLC bar, volume bar, and hit-bucket mark emission.

use std::sync::Arc;

use crate::data::{Candle, CandleStyle, YAxisSide};
use crate::math::{rect_path, rounded_bar_path};

use super::super::{
    HitBucket, Paint, Scale, SceneConfig, SceneOp, TextAlign, TextKind, TooltipRow, format_opt,
};

pub(super) struct CandleMarkCtx<'a> {
    pub(super) cfg: &'a SceneConfig,
    pub(super) y_scale: &'a Scale,
    pub(super) pad_t: f64,
    pub(super) price_h: f64,
    pub(super) slot_w: f64,
    pub(super) vol_pane: Option<(f64, f64)>,
    pub(super) max_vol: f64,
    pub(super) active_volumes: &'a [f64],
    pub(super) visible_overlays: &'a [(Arc<str>, Arc<str>, Vec<f64>)],
}

fn nan_row(name: &Arc<str>, color: &Arc<str>, cx: f64) -> TooltipRow {
    TooltipRow {
        name: Arc::clone(name),
        color: Arc::clone(color),
        raw: f64::NAN,
        value: Some("—".to_string()),
        px: Some(cx),
        py: None,
        y_axis: YAxisSide::Left,
    }
}

struct CandleLabels {
    open: Arc<str>,
    high: Arc<str>,
    low: Arc<str>,
    close: Arc<str>,
    vol: Arc<str>,
    col_up: Arc<str>,
    col_down: Arc<str>,
}

fn push_price_shape(
    ops: &mut Vec<SceneOp>,
    cx: f64,
    ys: (f64, f64, f64, f64),
    price_bounds: (f64, f64),
    body_w: f64,
    tick_w: f64,
    is_ohlc_bar: bool,
    paint: &Paint,
) {
    let (y_open, y_high, y_low, y_close) = ys;
    let (price_top, price_bot) = price_bounds;
    let w_top = y_high.min(y_low);
    let w_bot = y_high.max(y_low);
    if w_bot >= price_top && w_top <= price_bot {
        ops.push(SceneOp::Line {
            x1: cx,
            y1: w_top.clamp(price_top, price_bot),
            x2: cx,
            y2: w_bot.clamp(price_top, price_bot),
            stroke: paint.clone(),
            stroke_width: if is_ohlc_bar { 1.8 } else { 1.6 },
            dashed: false,
        });
    }
    if is_ohlc_bar {
        if y_open >= price_top && y_open <= price_bot {
            ops.push(SceneOp::Line {
                x1: cx - tick_w,
                y1: y_open,
                x2: cx,
                y2: y_open,
                stroke: paint.clone(),
                stroke_width: 1.8,
                dashed: false,
            });
        }
        if y_close >= price_top && y_close <= price_bot {
            ops.push(SceneOp::Line {
                x1: cx,
                y1: y_close,
                x2: cx + tick_w,
                y2: y_close,
                stroke: paint.clone(),
                stroke_width: 1.8,
                dashed: false,
            });
        }
    } else {
        let raw_top = y_open.min(y_close);
        let raw_h = (y_open - y_close).abs().max(2.0);
        let c_top = raw_top.clamp(price_top, price_bot);
        let c_bot = (raw_top + raw_h).clamp(price_top, price_bot);
        if c_bot > c_top {
            let body_d = rounded_bar_path(cx - body_w * 0.5, c_top, body_w, c_bot - c_top, 2.5);
            if !body_d.is_empty() {
                ops.push(SceneOp::Path {
                    d: body_d,
                    fill: paint.clone(),
                    fill_opacity: 0.92,
                    stroke: Paint::None,
                    stroke_width: 0.0,
                });
            }
        }
    }
}

fn build_candle_rows(
    mctx: &CandleMarkCtx<'_>,
    lbl: &CandleLabels,
    i: usize,
    cx: f64,
    ohlc: (f64, f64, f64, f64),
    ys: (f64, f64, f64, f64),
    vol_val: f64,
    col_arc: Arc<str>,
) -> Vec<TooltipRow> {
    let has_volume_pane = mctx.max_vol > 0.0;
    let mut rows =
        Vec::with_capacity(4 + usize::from(has_volume_pane) + mctx.visible_overlays.len());
    let push_price = |rows: &mut Vec<TooltipRow>, name: &Arc<str>, raw: f64, py: f64| {
        rows.push(TooltipRow {
            name: Arc::clone(name),
            color: Arc::clone(&col_arc),
            raw,
            value: None,
            px: Some(cx),
            py: Some(py),
            y_axis: YAxisSide::Left,
        });
    };
    push_price(&mut rows, &lbl.open, ohlc.0, ys.0);
    push_price(&mut rows, &lbl.high, ohlc.1, ys.1);
    push_price(&mut rows, &lbl.low, ohlc.2, ys.2);
    push_price(&mut rows, &lbl.close, ohlc.3, ys.3);
    if has_volume_pane {
        rows.push(TooltipRow {
            name: Arc::clone(&lbl.vol),
            color: col_arc,
            raw: vol_val,
            value: if vol_val.is_finite() {
                Some(crate::scene::format_compact_number(vol_val))
            } else {
                Some("—".to_string())
            },
            px: Some(cx),
            py: None,
            y_axis: YAxisSide::Left,
        });
    }
    for (name, col, vals) in mctx.visible_overlays {
        let ov = vals.get(i).copied().unwrap_or(f64::NAN);
        rows.push(TooltipRow {
            name: Arc::clone(name),
            color: Arc::clone(col),
            raw: ov,
            value: if ov.is_finite() { None } else { Some("—".to_string()) },
            px: Some(cx),
            py: if ov.is_finite() { Some(mctx.y_scale.map(ov)) } else { None },
            y_axis: YAxisSide::Left,
        });
    }
    rows
}

pub(super) fn emit_candle_marks(
    active_candles: &[Candle],
    mctx: &CandleMarkCtx<'_>,
    x_at: impl Fn(usize) -> f64,
    ops: &mut Vec<SceneOp>,
    hit_buckets: &mut Vec<HitBucket>,
) {
    let n = active_candles.len();
    let body_w = (mctx.slot_w * 0.54).clamp(4.0, 28.0);
    let vol_w = (mctx.slot_w * 0.58).clamp(2.0, 28.0);
    let tick_w = (body_w * 0.5).max(2.5);
    let is_ohlc_bar = mctx.cfg.candle_style == CandleStyle::OhlcBar;
    let has_volume_pane = mctx.max_vol > 0.0;

    let lbl = CandleLabels {
        open: Arc::from("Open"),
        high: Arc::from("High"),
        low: Arc::from("Low"),
        close: Arc::from("Close"),
        vol: Arc::from("Volume"),
        col_up: Arc::from(Paint::CandleUp.as_svg().as_ref()),
        col_down: Arc::from(Paint::CandleDown.as_svg().as_ref()),
    };

    let price_top = mctx.pad_t;
    let price_bot = mctx.pad_t + mctx.price_h;

    for (i, c) in active_candles.iter().enumerate() {
        let cx = x_at(i);
        let incomplete = !c.open.is_finite()
            || !c.high.is_finite()
            || !c.low.is_finite()
            || !c.close.is_finite();
        if incomplete {
            let mut rows = vec![
                nan_row(&lbl.open, &lbl.col_up, cx),
                nan_row(&lbl.high, &lbl.col_up, cx),
                nan_row(&lbl.low, &lbl.col_up, cx),
                nan_row(&lbl.close, &lbl.col_up, cx),
            ];
            if has_volume_pane {
                rows.push(nan_row(&lbl.vol, &lbl.col_up, cx));
            }
            for (name, col, _) in mctx.visible_overlays {
                rows.push(nan_row(name, col, cx));
            }
            hit_buckets.push(HitBucket {
                index: i,
                label: c.label.clone(),
                x: Some(cx),
                y: None,
                in_r: None,
                out_r: None,
                start_deg: None,
                end_deg: None,
                primary_value: None,
                rows,
            });
            continue;
        }
        let open = c.open;
        let close = c.close;
        let high = c.high.max(open.max(close));
        let low = c.low.min(open.min(close));
        let up = close >= open;
        let paint = if up { Paint::CandleUp } else { Paint::CandleDown };
        let col_arc = if up { Arc::clone(&lbl.col_up) } else { Arc::clone(&lbl.col_down) };
        let ys = (
            mctx.y_scale.map(open),
            mctx.y_scale.map(high),
            mctx.y_scale.map(low),
            mctx.y_scale.map(close),
        );
        push_price_shape(ops, cx, ys, (price_top, price_bot), body_w, tick_w, is_ohlc_bar, &paint);

        let vol_val = mctx.active_volumes.get(i).copied().unwrap_or(f64::NAN);
        if let Some((vol_top, vol_h)) = mctx.vol_pane
            && vol_val.is_finite()
            && vol_val > 0.0
        {
            let ratio = (vol_val / mctx.max_vol).clamp(0.0, 1.0);
            let bar_h = (ratio * vol_h).max(1.5);
            let bar_y = vol_top + vol_h - bar_h;
            let vd = rect_path(cx - vol_w * 0.5, bar_y, vol_w, vol_top + vol_h);
            if !vd.is_empty() {
                ops.push(SceneOp::Path {
                    d: vd,
                    fill: paint,
                    fill_opacity: 0.52,
                    stroke: Paint::None,
                    stroke_width: 0.0,
                });
            }
        }

        if mctx.cfg.show_labels
            && n <= 16
            && ys.1.min(ys.2) <= price_bot
            && ys.1.max(ys.2) >= price_top
        {
            ops.push(SceneOp::Text {
                x: cx,
                y: (ys.1 - 6.0).clamp(price_top + 10.0, (price_bot - 4.0).max(price_top + 10.0)),
                text: format_opt(mctx.cfg.y_formatter.as_ref(), close),
                align: TextAlign::Middle,
                kind: TextKind::Value,
            });
        }

        let rows =
            build_candle_rows(mctx, &lbl, i, cx, (open, high, low, close), ys, vol_val, col_arc);
        hit_buckets.push(HitBucket {
            index: i,
            label: c.label.clone(),
            x: Some(cx),
            y: None,
            in_r: None,
            out_r: None,
            start_deg: None,
            end_deg: None,
            primary_value: Some(close),
            rows,
        });
    }
}
