//! Regression tests for PR #49: bounds-checked aggregates and CSV formula-injection guards.

use std::rc::Rc;

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, ExportData, LocalProvider, csv_field, to_csv,
};

#[derive(Clone, Debug, PartialEq)]
struct Row {
    val: f64,
}

#[test]
fn aggregates_for_indices_ignores_out_of_bounds_without_panicking() {
    let rows: Rc<[Row]> = vec![Row { val: 10.0 }, Row { val: 20.0 }].into();
    let cols = [ColumnDef {
        key: "val".into(),
        value: Some(|r: &Row| CellValue::Number(r.val)),
        keyed_value: None,
        sort_num: None,
        sort_key: None,
    }];
    let provider = LocalProvider::new(rows, &cols);
    let aggs = provider.aggregates_for_indices(&[0, 999_999, 1], &[("val".into(), Aggregate::Sum)]);
    assert_eq!(aggs, vec![("val".to_string(), AggValue::Num(30.0))]);
}

#[test]
fn csv_field_and_to_csv_neutralize_formula_injection_and_preserve_numbers() {
    assert_eq!(csv_field("=SUM(A1)"), "'=SUM(A1)");
    assert_eq!(csv_field("+cmd|' /C calc'!A0"), "'+cmd|' /C calc'!A0");
    assert_eq!(csv_field("-1+1"), "'-1+1");
    assert_eq!(csv_field("@SUM(1+1)"), "'@SUM(1+1)");
    assert_eq!(csv_field("\t=1"), "'\t=1");
    assert_eq!(csv_field("\r=1"), "\"'\r=1\"");
    assert_eq!(csv_field("-42.5"), "-42.5");
    assert_eq!(csv_field("+3.14"), "+3.14");
    assert_eq!(csv_field("a,\"b\""), "\"a,\"\"b\"\"\"");

    let data = ExportData {
        title: "t".to_string(),
        headers: vec!["Expr".to_string(), "Num".to_string()],
        rows: vec![vec!["=1+1".to_string(), "-42.5".to_string()]],
    };
    assert_eq!(to_csv(&data), "Expr,Num\n'=1+1,-42.5\n");
}
