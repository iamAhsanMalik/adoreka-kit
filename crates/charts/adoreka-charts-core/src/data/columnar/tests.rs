//! Unit tests for columnar series types.

use std::sync::Arc;

use super::*;
use crate::data::YAxisSide;

#[test]
fn columnar_series_validates_lengths_and_converts() {
    let err = NumericSeries::try_with_x("s", vec![1.0], vec![10.0, 20.0]).unwrap_err();
    assert_eq!(err, ColumnarError::LengthMismatch { expected: 2, found: 1 });

    let num = NumericSeries::try_with_x("temp", vec![1.0, 2.0], vec![24.5, 25.0])
        .unwrap()
        .with_color("#38bdf8")
        .with_y_axis(YAxisSide::Right);
    assert_eq!(num.len(), 2);
    let num_ref = num.as_ref();
    assert_eq!(num_ref.y(), &[24.5, 25.0]);
    assert_eq!(num_ref.color(), Some("#38bdf8"));
    assert_eq!(num_ref.y_axis(), YAxisSide::Right);
    assert_eq!(num.to_chart_series().y_axis, YAxisSide::Right);

    let borrowed = NumericSeriesRef::try_new("b", &[0.0, 1.0], &[3.0, 4.0])
        .unwrap()
        .with_color("#22c55e")
        .with_y_axis(YAxisSide::Right);
    assert_eq!(borrowed.x(), Some(&[0.0, 1.0][..]));
    assert_eq!(borrowed.color(), Some("#22c55e"));
    assert_eq!(borrowed.y_axis(), YAxisSide::Right);
    assert!(NumericSeriesRef::try_new("bad", &[0.0], &[3.0, 4.0]).is_err());

    let labels = vec![Arc::from("Jan"), Arc::from("Feb")];
    let cat = CategoricalSeries::try_new("sales", labels.clone(), vec![100.0, 150.0])
        .unwrap()
        .with_color("#f59e0b")
        .with_y_axis(YAxisSide::Right);
    let cat_ref = cat.as_ref();
    assert_eq!(cat_ref.name(), "sales");
    assert_eq!(cat_ref.color(), Some("#f59e0b"));
    assert_eq!(cat_ref.y_axis(), YAxisSide::Right);
    assert_eq!(cat_ref.labels().get(0), Some("Jan"));
    assert_eq!(cat.to_chart_series().points.len(), 2);
    assert!(CategoricalSeries::try_new("bad", vec![Arc::from("Jan")], vec![]).is_err());
    assert!(CategoricalSeriesRef::try_from_arc("bad", &labels, &[1.0]).is_err());

    let str_cat = CategoricalSeriesRef::try_new("s", &["Q1", "Q2"], &[1.0, 2.0]).unwrap();
    assert_eq!(str_cat.labels().get(1), Some("Q2"));
}

#[test]
fn streaming_rolling_window_preserves_invariants() {
    let mut s = NumericSeries::with_xy_capacity("live", 8);
    assert_eq!(s.push_y(1.0), Err(ColumnarError::ModeMismatch { expected_explicit_x: true }));
    let mut even = NumericSeries::with_capacity("even", 4);
    assert_eq!(
        even.push_xy(0.0, 1.0),
        Err(ColumnarError::ModeMismatch { expected_explicit_x: false })
    );
    s.push_xy(0.0, 10.0).unwrap();
    s.push_xy(1.0, 20.0).unwrap();
    s.push_xy(2.0, 30.0).unwrap();
    s.retain_latest(2);
    assert_eq!(s.x(), Some(&[1.0, 2.0][..]));
    assert_eq!(s.y(), &[20.0, 30.0]);
    s.truncate(1);
    assert_eq!(s.len(), 1);
    s.clear();
    assert!(s.is_empty());

    let mut c = CategoricalSeries::with_capacity("cat", 4);
    c.push("A", 1.0);
    c.push("B", 2.0);
    c.push("C", 3.0);
    c.drain_oldest(1);
    assert_eq!(c.values(), &[2.0, 3.0]);
    let (name, lbls, vals) = c.into_parts();
    assert_eq!(name.as_ref(), "cat");
    assert_eq!(lbls.len(), vals.len());
}
