//! Regression tests for PR #44: `Scale::Time`/`Log` edge handling and `O(N)` indicators.

// Test window lengths and indices are small integers well within `f64` exact precision.
#![allow(clippy::cast_precision_loss)]

use adoreka_charts_core::{Scale, bollinger_bands, sma};

#[test]
fn scale_time_map_and_log_invert_handle_edges() {
    let time_inv = Scale::Time {
        domain_min_ms: 2_000.0,
        domain_max_ms: 1_000.0,
        range_start: 0.0,
        range_end: 100.0,
    };
    assert!((time_inv.map(2_000.0) - 0.0).abs() < 1e-9);
    assert!((time_inv.map(1_500.0) - 50.0).abs() < 1e-9);
    assert!((time_inv.map(1_000.0) - 100.0).abs() < 1e-9);
    assert!(time_inv.map(f64::NAN).is_nan());
    assert!(time_inv.map(f64::INFINITY).is_nan());
    assert!(time_inv.invert(f64::NAN).is_nan());

    let time_eq = Scale::Time {
        domain_min_ms: 500.0,
        domain_max_ms: 500.0,
        range_start: 20.0,
        range_end: 200.0,
    };
    assert!((time_eq.map(500.0) - 20.0).abs() < 1e-9);

    let time_huge = Scale::Time {
        domain_min_ms: -1e308,
        domain_max_ms: 1e308,
        range_start: 0.0,
        range_end: 100.0,
    };
    assert!((time_huge.map(0.0) - 50.0).abs() < 1e-6);
    assert!(time_huge.invert(50.0).is_finite());

    let log = Scale::Log {
        base: 10.0,
        domain_min: 1.0,
        domain_max: 1_000.0,
        range_start: 0.0,
        range_end: 300.0,
    };
    assert!(log.invert(f64::NAN).is_nan());
    assert!(log.invert(f64::INFINITY).is_nan());
    assert!((log.invert(100.0) - 10.0).abs() < 1e-6);
}

#[test]
fn rolling_sma_and_bollinger_match_naive_with_gaps_and_large_series() {
    let mut values: Vec<f64> =
        (0..1_200).map(|i| 100.0 + (f64::from(i) * 0.13).sin() * 12.0).collect();
    values[300] = f64::NAN;
    values[750] = f64::INFINITY;
    let period = 20;
    let got_sma = sma(&values, period);
    let got_bb = bollinger_bands(&values, period, 2.0);

    for i in 0..values.len() {
        if i + 1 < period || values[i + 1 - period..=i].iter().any(|v| !v.is_finite()) {
            assert!(got_sma[i].is_nan(), "expected NaN SMA at {i}");
            assert!(got_bb.middle[i].is_nan(), "expected NaN BB at {i}");
            continue;
        }
        let win = &values[i + 1 - period..=i];
        let mean = win.iter().sum::<f64>() / (period as f64);
        let var = win.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (period as f64);
        let sd = var.sqrt();
        assert!((got_sma[i] - mean).abs() < 1e-9, "SMA mismatch at {i}");
        assert!((got_bb.middle[i] - mean).abs() < 1e-9, "BB mid mismatch at {i}");
        assert!((got_bb.upper[i] - (mean + 2.0 * sd)).abs() < 1e-8, "BB upper mismatch at {i}");
        assert!((got_bb.lower[i] - (mean - 2.0 * sd)).abs() < 1e-8, "BB lower mismatch at {i}");
    }

    let large: Vec<f64> = (0..20_000).map(|i| 50.0 + (f64::from(i) * 0.01).cos()).collect();
    let large_sma = sma(&large, 200);
    let large_bb = bollinger_bands(&large, 200, 2.0);
    assert!(large_sma[19_999].is_finite());
    assert!(large_bb.upper[19_999] > large_bb.middle[19_999]);
    assert!(large_bb.lower[19_999] < large_bb.middle[19_999]);
}

#[test]
fn candlestick_build_chart_scene_sanitizes_invalid_dimensions() {
    use adoreka_charts_core::{ChartKind, SceneConfig, build_chart_scene};
    use std::collections::BTreeSet;

    let mut cfg = SceneConfig::default();
    cfg.kind = ChartKind::Candlestick;
    cfg.width = f64::NAN;
    cfg.height = -10.0;
    let scene = build_chart_scene(&[], &[], &BTreeSet::new(), &cfg);
    assert!(scene.width.is_finite() && scene.width >= 120.0);
    assert!(scene.height.is_finite() && scene.height >= 60.0);
}
