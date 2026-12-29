//! OHLC bucket aggregation, auxiliary series alignment, and Y-bound helpers for candlesticks.

use crate::data::{Candle, DEFAULT_PALETTE};

#[inline]
pub(super) fn resolve_overlay_color<'a>(
    palette: &'a [String],
    explicit: Option<&'a str>,
    idx: usize,
) -> &'a str {
    if let Some(c) = explicit {
        return c;
    }
    if palette.is_empty() {
        DEFAULT_PALETTE[idx % DEFAULT_PALETTE.len()]
    } else {
        palette[idx % palette.len()].as_str()
    }
}

/// OHLC-preserving bucket aggregation using `u128` index math to avoid overflow on 32-bit/wasm32.
/// Returns `(aggregated_candles, inclusive_raw_source_spans)`.
pub(super) fn aggregate_candles_ohlc(
    candles: &[Candle],
    target: usize,
    base_offset: usize,
) -> (Vec<Candle>, Vec<(usize, usize)>) {
    let n = candles.len();
    let buckets = target.max(1).min(n);
    let mut out = Vec::with_capacity(buckets);
    let mut spans = Vec::with_capacity(buckets);

    for bi in 0..buckets {
        let start = ((bi as u128 * n as u128) / buckets as u128) as usize;
        let end =
            ((((bi + 1) as u128 * n as u128) / buckets as u128) as usize).max(start + 1).min(n);
        let slice = &candles[start..end];

        let open = slice.iter().find_map(|c| c.open.is_finite().then_some(c.open));
        let close = slice.iter().rev().find_map(|c| c.close.is_finite().then_some(c.close));

        let mut high = f64::NEG_INFINITY;
        let mut low = f64::INFINITY;
        for c in slice {
            for v in [c.open, c.high, c.low, c.close] {
                if v.is_finite() {
                    if v > high {
                        high = v;
                    }
                    if v < low {
                        low = v;
                    }
                }
            }
        }

        let (safe_open, safe_high, safe_low, safe_close) =
            if open.is_none() && close.is_none() && !high.is_finite() && !low.is_finite() {
                (f64::NAN, f64::NAN, f64::NAN, f64::NAN)
            } else {
                let o =
                    open.or(close).or_else(|| high.is_finite().then_some(high)).unwrap_or(f64::NAN);
                let cl = close.or(open).or_else(|| low.is_finite().then_some(low)).unwrap_or(o);
                let hi = if high.is_finite() { high } else { o.max(cl) };
                let lo = if low.is_finite() { low } else { o.min(cl) };
                (o, hi, lo, cl)
            };

        out.push(Candle {
            label: slice[0].label.clone(),
            open: safe_open,
            high: safe_high,
            low: safe_low,
            close: safe_close,
        });
        spans.push((base_offset + start, base_offset + end.saturating_sub(1)));
    }
    (out, spans)
}

/// Aligns a per-candle numeric slice (volumes or overlay indicator values) through `cont_x.order`,
/// `brush_range`, and optional OHLC `source_spans`.
pub(super) fn align_auxiliary_series(
    raw_len: usize,
    value_at_raw: impl Fn(usize) -> f64,
    order: Option<&[usize]>,
    base_offset: usize,
    brushed_len: usize,
    agg_spans: Option<&[(usize, usize)]>,
    sum_bucket: bool,
) -> Vec<f64> {
    let raw_index = |sorted_pos: usize| -> usize {
        order.and_then(|ord| ord.get(sorted_pos).copied()).unwrap_or(sorted_pos)
    };

    if let Some(spans) = agg_spans {
        let mut out = Vec::with_capacity(spans.len());
        for &(lo, hi) in spans {
            let start = lo.min(raw_len);
            let end = (hi + 1).min(raw_len);
            if sum_bucket {
                let mut sum = 0.0_f64;
                let mut any = false;
                for pos in start..end {
                    let v = value_at_raw(raw_index(pos));
                    if v.is_finite() && v >= 0.0 {
                        sum += v;
                        any = true;
                    }
                }
                out.push(if any && sum.is_finite() { sum } else { f64::NAN });
            } else {
                let mut last = f64::NAN;
                for pos in (start..end).rev() {
                    let v = value_at_raw(raw_index(pos));
                    if v.is_finite() {
                        last = v;
                        break;
                    }
                }
                out.push(last);
            }
        }
        out
    } else {
        (0..brushed_len).map(|k| value_at_raw(raw_index(base_offset + k))).collect()
    }
}

pub(super) fn candle_y_bounds(
    candles: &[Candle],
    overlay_values: &[Vec<f64>],
    is_log_y: bool,
) -> (f64, f64) {
    let mut auto_min = f64::INFINITY;
    let mut auto_pos_min = f64::INFINITY;
    let mut auto_max = f64::NEG_INFINITY;
    for c in candles {
        for v in [c.open, c.high, c.low, c.close] {
            if v.is_finite() {
                auto_min = auto_min.min(v);
                if v > 0.0 {
                    auto_pos_min = auto_pos_min.min(v);
                }
                auto_max = auto_max.max(v);
            }
        }
    }
    for vals in overlay_values {
        for &v in vals {
            if v.is_finite() {
                auto_min = auto_min.min(v);
                if v > 0.0 {
                    auto_pos_min = auto_pos_min.min(v);
                }
                auto_max = auto_max.max(v);
            }
        }
    }
    if !auto_min.is_finite() || !auto_max.is_finite() {
        (if is_log_y { 1.0 } else { 0.0 }, 10.0)
    } else if is_log_y {
        let lo = if auto_pos_min.is_finite() { auto_pos_min } else { 1.0 };
        (lo, auto_max.max(lo * 1.01))
    } else {
        (auto_min, auto_max)
    }
}

/// Clips a polyline vertically to `[y_min, y_max]` (inserting `NaN` breaks across exits) so
/// zoomed indicator overlays never bleed into the lower Volume pane.
pub(super) fn clip_polyline_to_y(pts: &[(f64, f64)], y_min: f64, y_max: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(pts.len());
    let mut prev: Option<(f64, f64)> = None;
    for &(x, y) in pts {
        if !x.is_finite() || !y.is_finite() {
            out.push((x, f64::NAN));
            prev = None;
            continue;
        }
        let inside = y >= y_min && y <= y_max;
        if let Some((px, py)) = prev {
            let p_in = py >= y_min && py <= y_max;
            if p_in && inside {
                out.push((x, y));
            } else {
                let dy = y - py;
                if dy.abs() > 0.0 && dy.is_finite() {
                    let (lo_t, hi_t) = if dy > 0.0 {
                        ((y_min - py) / dy, (y_max - py) / dy)
                    } else {
                        ((y_max - py) / dy, (y_min - py) / dy)
                    };
                    let t0 = lo_t.max(0.0);
                    let t1 = hi_t.min(1.0);
                    if t0 <= t1 {
                        if !p_in {
                            out.push((px + (x - px) * t0, py + dy * t0));
                        }
                        out.push((px + (x - px) * t1, py + dy * t1));
                        if !inside {
                            out.push((x, f64::NAN));
                        }
                    } else if p_in {
                        out.push((x, f64::NAN));
                    }
                }
            }
        } else if inside {
            out.push((x, y));
        }
        prev = Some((x, y));
    }
    out
}
