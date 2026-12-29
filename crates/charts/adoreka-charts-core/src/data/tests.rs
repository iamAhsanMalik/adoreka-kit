//! Unit tests for core data models and number formatting.

use super::*;

#[test]
fn test_format_number_edges() {
    assert_eq!(format_number(0.0), "0");
    assert_eq!(format_number(-0.0), "0");
    assert_eq!(format_number(-0.000_000_1), "-1.00e-7");
    assert_eq!(format_number(-0.01), "-0.010");
    assert_eq!(format_number(999_950.0), "1.0M");
    assert_eq!(format_number(9_999.99), "10.0k");
    assert_eq!(format_number(482_000.0), "482.0k");
    assert_eq!(format_number(f64::NAN), "0");
    assert_eq!(format_number(f64::INFINITY), "0");
}

#[test]
fn test_chart_kind_as_str() {
    assert_eq!(ChartKind::RadialBar.as_str(), "radial-bar");
    assert_eq!(ChartKind::Scatter.as_str(), "scatter");
    assert_eq!(ChartKind::Candlestick.as_str(), "candlestick");
    assert_eq!(ChartKind::Waterfall.as_str(), "waterfall");
    assert_eq!(CandleStyle::Candlestick.as_str(), "candlestick");
    assert_eq!(CandleStyle::OhlcBar.as_str(), "ohlc-bar");
}

#[test]
// Test asserts exact literal OHLC fields assigned by Candle::new without arithmetic.
#[allow(clippy::float_cmp)]
fn candle_new_sets_fields() {
    let c = Candle::new("Mon", 10.0, 14.0, 9.0, 12.5);
    assert_eq!(c.label, "Mon");
    assert_eq!(c.open, 10.0);
    assert_eq!(c.high, 14.0);
    assert_eq!(c.low, 9.0);
    assert_eq!(c.close, 12.5);
}
