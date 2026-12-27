//! Regression tests for PR #43: total order transitivity across `CellValue::Int` and `Number`.

// This test intentionally exercises `i64 as f64` rounding boundaries at `2^53`, `i64::MIN`, and `i64::MAX`.
#![allow(clippy::cast_precision_loss)]

use std::cmp::Ordering;

use adoreka_grid_core::CellValue;

#[test]
fn cell_value_ord_is_reflexive_antisymmetric_and_transitive_at_f64_boundaries() {
    let p53 = 1_i64 << 53;
    let values = vec![
        CellValue::Empty,
        CellValue::Bool(false),
        CellValue::Bool(true),
        CellValue::Number(f64::NEG_INFINITY),
        CellValue::Int(i64::MIN),
        CellValue::Number(-9_223_372_036_854_775_808.0), // -2^63 == i64::MIN
        CellValue::Number(-5.5),
        CellValue::Int(-5),
        CellValue::Number(-0.0),
        CellValue::Int(0),
        CellValue::Number(0.0),
        CellValue::Number(0.5),
        CellValue::Int(1),
        CellValue::Int(p53 - 1),
        CellValue::Number((p53 - 1) as f64),
        CellValue::Int(p53),
        CellValue::Number(p53 as f64),
        CellValue::Int(p53 + 1),
        CellValue::Int(i64::MAX),
        CellValue::Number(9_223_372_036_854_775_808.0), // +2^63 > i64::MAX
        CellValue::Number(f64::INFINITY),
        CellValue::Number(f64::NAN),
        CellValue::Text("alpha".to_owned()),
    ];

    for a in &values {
        assert_eq!(a.cmp(a), Ordering::Equal, "reflexivity failed for {a:?}");
        for b in &values {
            assert_eq!(a.cmp(b), b.cmp(a).reverse(), "antisymmetry failed for ({a:?}, {b:?})");
            for c in &values {
                let ab = a.cmp(b);
                let bc = b.cmp(c);
                let ac = a.cmp(c);
                if ab == Ordering::Equal && bc == Ordering::Equal {
                    assert_eq!(ac, Ordering::Equal, "eq transitivity failed: {a:?}, {b:?}, {c:?}");
                }
                if ab != Ordering::Greater && bc != Ordering::Greater {
                    assert_ne!(
                        ac,
                        Ordering::Greater,
                        "le transitivity failed: {a:?}, {b:?}, {c:?}"
                    );
                }
                if ab == Ordering::Less && bc == Ordering::Less {
                    assert_eq!(ac, Ordering::Less, "lt transitivity failed: {a:?}, {b:?}, {c:?}");
                }
            }
        }
    }

    assert_eq!(CellValue::Int(p53).cmp(&CellValue::Number(p53 as f64)), Ordering::Equal);
    assert_eq!(CellValue::Int(p53 + 1).cmp(&CellValue::Number(p53 as f64)), Ordering::Greater);
    assert_eq!(CellValue::Int(i64::MAX).cmp(&CellValue::Number(i64::MAX as f64)), Ordering::Less);
    assert_eq!(CellValue::Int(i64::MIN).cmp(&CellValue::Number(i64::MIN as f64)), Ordering::Equal);
    assert_eq!(CellValue::Number(-0.0).cmp(&CellValue::Number(0.0)), Ordering::Equal);
    assert_eq!(CellValue::Int(0).cmp(&CellValue::Number(-0.0)), Ordering::Equal);
    assert_eq!(CellValue::Int(-5).cmp(&CellValue::Number(-5.5)), Ordering::Greater);
    assert_eq!(CellValue::Int(5).cmp(&CellValue::Number(5.5)), Ordering::Less);
}

#[test]
fn cell_value_mixed_vec_sorts_without_panic() {
    let p53 = 1_i64 << 53;
    let mut vals = vec![
        CellValue::Number(f64::NAN),
        CellValue::Int(p53 + 1),
        CellValue::Number(p53 as f64),
        CellValue::Int(p53),
        CellValue::Number(-0.0),
        CellValue::Int(i64::MAX),
        CellValue::Int(i64::MIN),
        CellValue::Number(f64::NEG_INFINITY),
        CellValue::Number(f64::INFINITY),
        CellValue::Text("z".to_owned()),
        CellValue::Empty,
    ];
    vals.sort();
    for pair in vals.windows(2) {
        if let [a, b] = pair {
            assert!(a <= b, "not sorted: {a:?} > {b:?}");
        }
    }
}
