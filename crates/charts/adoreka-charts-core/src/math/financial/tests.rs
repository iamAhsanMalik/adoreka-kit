//! Unit tests for financial transforms and waterfall steps.

use super::*;
use crate::data::Candle;

fn approx(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() <= eps, "expected {a} ≈ {b} within {eps} (diff = {})", (a - b).abs());
}

#[test]
fn heikin_ashi_matches_reference_formula_and_survives_nan() {
    let candles = vec![
        Candle::new("D1", 100.0, 110.0, 95.0, 105.0),
        Candle::new("D2", 105.0, 115.0, 102.0, 112.0),
        Candle::new("D3", f64::NAN, 115.0, 102.0, 112.0),
        Candle::new("D4", 112.0, 120.0, 108.0, 118.0),
    ];
    let ha = heikin_ashi(&candles);
    assert_eq!(ha.len(), 4);
    approx(ha[0].close, 102.5, 1e-12);
    approx(ha[0].open, 102.5, 1e-12);
    approx(ha[0].high, 110.0, 1e-12);
    approx(ha[0].low, 95.0, 1e-12);
    approx(ha[1].close, 108.5, 1e-12);
    approx(ha[1].open, 102.5, 1e-12);
    approx(ha[1].high, 115.0, 1e-12);
    approx(ha[1].low, 102.0, 1e-12);
    assert!(ha[2].close.is_nan());
    approx(ha[3].open, 105.5, 1e-12);
    approx(ha[3].close, 114.5, 1e-12);
}

#[test]
fn sma_ema_and_bollinger_exact_and_edge_cases() {
    let vals = [10.0, 12.0, 14.0, 16.0, 18.0];
    let s = sma(&vals, 3);
    assert!(s[0].is_nan() && s[1].is_nan());
    approx(s[2], 12.0, 1e-12);
    approx(s[3], 14.0, 1e-12);
    approx(s[4], 16.0, 1e-12);

    let e = ema(&vals, 3);
    assert!(e[0].is_nan() && e[1].is_nan());
    approx(e[2], 12.0, 1e-12);
    approx(e[3], 14.0, 1e-12);
    approx(e[4], 16.0, 1e-12);

    let bb = bollinger_bands(&vals, 3, 2.0);
    let sd = (8.0_f64 / 3.0).sqrt();
    approx(bb.middle[2], 12.0, 1e-12);
    approx(bb.upper[2], 12.0 + 2.0 * sd, 1e-12);
    approx(bb.lower[2], 12.0 - 2.0 * sd, 1e-12);

    assert!(sma(&vals, 0).iter().all(|v| v.is_nan()));
    assert!(ema(&vals, 0).iter().all(|v| v.is_nan()));
    assert!(bollinger_bands(&vals, 0, 2.0).middle.iter().all(|v| v.is_nan()));
    assert!(bollinger_bands(&vals, 3, -1.0).middle.iter().all(|v| v.is_nan()));
    assert_eq!(sma(&[], 3), [] as [f64; 0]);
    assert_eq!(ema(&[], 3), [] as [f64; 0]);
    assert_eq!(bollinger_bands(&[], 3, 2.0).upper, [] as [f64; 0]);
}

#[test]
fn extreme_finite_values_never_overflow() {
    let big = [1e308, -1e308, 1e308, -1e308];
    let s = sma(&big, 2);
    assert!(s[1].is_finite() && s[2].is_finite() && s[3].is_finite());

    let e = ema(&big, 2);
    assert!(e[1].is_finite() && e[2].is_finite() && e[3].is_finite());

    let bb = bollinger_bands(&big, 2, 1.0);
    assert!(bb.middle[1].is_finite());
    assert!(bb.upper[1].is_finite());
    assert!(bb.lower[1].is_finite());
    assert!(bb.upper[1] >= bb.middle[1]);
    assert!(bb.lower[1] <= bb.middle[1]);

    let ha = heikin_ashi(&[Candle::new("Big", 1e308, 1e308, 1e308, 1e308)]);
    assert!(ha[0].open.is_finite() && ha[0].close.is_finite());
}

#[test]
fn waterfall_steps_handle_deltas_subtotals_and_totals() {
    let mut totals = std::collections::BTreeSet::new();
    totals.insert(3);
    totals.insert(6);
    let vals = [100_000.0, -5_000.0, -2_000.0, 0.0, -20_000.0, -8_000.0, 0.0];
    let steps = compute_waterfall_steps(&vals, &totals);
    assert_eq!(steps.len(), 7);
    assert_eq!(steps[0].kind, WaterfallStepKind::Increase);
    approx(steps[0].start, 0.0, 1e-9);
    approx(steps[0].end, 100_000.0, 1e-9);
    assert_eq!(steps[1].kind, WaterfallStepKind::Decrease);
    approx(steps[1].start, 100_000.0, 1e-9);
    approx(steps[1].end, 95_000.0, 1e-9);
    assert_eq!(steps[3].kind, WaterfallStepKind::Total);
    approx(steps[3].start, 0.0, 1e-9);
    approx(steps[3].end, 93_000.0, 1e-9);
    approx(steps[4].start, 93_000.0, 1e-9);
    approx(steps[4].end, 73_000.0, 1e-9);
    assert_eq!(steps[6].kind, WaterfallStepKind::Total);
    approx(steps[6].start, 0.0, 1e-9);
    approx(steps[6].end, 65_000.0, 1e-9);
}
