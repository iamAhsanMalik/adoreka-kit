//! Regression tests for NaN/Empty filter exclusion, `Combine::Any` unknown-key parity,
//! and case-insensitive grouping in `adoreka-grid-core`.

use std::rc::Rc;

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, Filter, FilterModel, FilterOp, FilterStage,
    GridQuery, LocalProvider, QueryStage,
};

#[derive(Clone, Debug)]
struct Item {
    id: &'static str,
    group: &'static str,
    score: CellValue,
}

fn items() -> Vec<Item> {
    vec![
        Item { id: "low", group: "apple", score: CellValue::Number(1.0) },
        Item { id: "exact", group: "Apple", score: CellValue::Number(10.0) },
        Item { id: "nan", group: "APPLE", score: CellValue::Number(f64::NAN) },
        Item { id: "empty", group: "café", score: CellValue::Empty },
        Item { id: "mid", group: "Café", score: CellValue::Number(5.0) },
    ]
}

fn cols() -> Vec<ColumnDef<Item>> {
    vec![
        ColumnDef::new("group").typed(|r: &Item| CellValue::Text(r.group.to_owned())),
        ColumnDef::new("score").typed(|r: &Item| r.score.clone()),
    ]
}

fn ids_from_provider(
    rows: Rc<[Item]>,
    columns: &[ColumnDef<Item>],
    filters: FilterModel,
) -> Vec<&'static str> {
    let provider = LocalProvider::new(rows, columns);
    let query = GridQuery { filters, page_size: 20, ..GridQuery::default() };
    provider.filtered_indices(&query).into_iter().filter_map(|i| provider_id(i)).collect()
}

fn provider_id(index: usize) -> Option<&'static str> {
    match index {
        0 => Some("low"),
        1 => Some("exact"),
        2 => Some("nan"),
        3 => Some("empty"),
        4 => Some("mid"),
        _ => None,
    }
}

fn ids_from_stage(
    rows: Vec<Item>,
    columns: &[ColumnDef<Item>],
    filters: &FilterModel,
) -> Vec<&'static str> {
    FilterStage::new(filters).apply(rows, columns).into_iter().map(|r| r.id).collect()
}

fn assert_both_match(filters: FilterModel, expected: &[&'static str]) {
    let rows = items();
    let columns = cols();
    let via_stage = ids_from_stage(rows.clone(), &columns, &filters);
    let via_provider = ids_from_provider(Rc::from(rows), &columns, filters);
    assert_eq!(via_stage, expected, "FilterStage mismatch");
    assert_eq!(via_provider, expected, "LocalProvider mismatch");
}

#[test]
fn nan_fails_ordering_and_equality_and_passes_not_equals() {
    let operands = [CellValue::Number(5.0), CellValue::Int(5), CellValue::Text("5".to_owned())];
    for operand in operands {
        for op in [
            FilterOp::GreaterThan,
            FilterOp::GreaterOrEqual,
            FilterOp::LessThan,
            FilterOp::LessOrEqual,
            FilterOp::Equals,
        ] {
            let model = FilterModel::new().with(Filter::new("score", op.clone(), operand.clone()));
            let via_stage = ids_from_stage(items(), &cols(), &model);
            let via_provider = ids_from_provider(Rc::from(items()), &cols(), model);
            assert_eq!(via_stage, via_provider, "parity failed for {op:?} {operand:?}");
            assert!(!via_stage.contains(&"nan"), "NaN must not match {op:?} against {operand:?}");
            assert!(
                !via_stage.contains(&"empty"),
                "Empty must not match {op:?} against {operand:?}"
            );
        }

        let neq =
            FilterModel::new().with(Filter::new("score", FilterOp::NotEquals, operand.clone()));
        let via_stage = ids_from_stage(items(), &cols(), &neq);
        let via_provider = ids_from_provider(Rc::from(items()), &cols(), neq);
        assert_eq!(via_stage, via_provider);
        assert!(via_stage.contains(&"nan"), "NaN must pass NotEquals against {operand:?}");
    }
}

#[test]
fn nan_operand_never_matches_numeric_rows_on_equality_or_ordering() {
    for operand in [CellValue::Number(f64::NAN), CellValue::Text("NaN".to_owned())] {
        for op in [
            FilterOp::Equals,
            FilterOp::GreaterThan,
            FilterOp::GreaterOrEqual,
            FilterOp::LessThan,
            FilterOp::LessOrEqual,
        ] {
            let model = FilterModel::new().with(Filter::new("score", op.clone(), operand.clone()));
            assert_both_match(model, &[]);
        }

        let neq = FilterModel::new().with(Filter::new("score", FilterOp::NotEquals, operand));
        assert_both_match(neq, &["low", "exact", "nan", "empty", "mid"]);
    }
}

#[test]
fn combine_any_and_all_skip_unknown_column_keys_identically() {
    let none_match = FilterModel::new()
        .with(Filter::equals("score", 999_i64))
        .with(Filter::equals("unknown_col", 1_i64))
        .any();
    assert_both_match(none_match, &[]);

    let one_match = FilterModel::new()
        .with(Filter::equals("score", 10_i64))
        .with(Filter::equals("unknown_col", 1_i64))
        .any();
    assert_both_match(one_match, &["exact"]);

    let all_with_unknown = FilterModel::new()
        .with(Filter::equals("score", 10_i64))
        .with(Filter::equals("unknown_col", 1_i64));
    assert_both_match(all_with_unknown, &["exact"]);

    let only_unknown_any = FilterModel::new().with(Filter::equals("unknown_col", 1_i64)).any();
    assert_both_match(only_unknown_any, &["low", "exact", "nan", "empty", "mid"]);

    let only_unknown_all = FilterModel::new().with(Filter::equals("unknown_col", 1_i64));
    assert_both_match(only_unknown_all, &["low", "exact", "nan", "empty", "mid"]);
}

#[test]
fn grouped_indices_merges_case_insensitively_preserving_first_seen_label() {
    let rows: Rc<[Item]> = Rc::from(items());
    let columns = cols();
    let provider = LocalProvider::new(rows, &columns);
    let query = GridQuery {
        aggregates: vec![("score".to_owned(), Aggregate::Sum)],
        page_size: 20,
        ..GridQuery::default()
    };

    let groups = provider.grouped_indices(&query, "group");
    assert_eq!(groups.len(), 2);

    let first = groups.first();
    assert!(first.is_some());
    if let Some(g) = first {
        assert_eq!(g.key, "apple");
        assert_eq!(g.indices, vec![0, 1, 2]);
        assert!(matches!(
            g.aggregates.first(),
            Some((k, AggValue::Num(v))) if k == "score" && (*v - 11.0).abs() <= f64::EPSILON
        ));
    }

    let second = groups.get(1);
    assert!(second.is_some());
    if let Some(g) = second {
        assert_eq!(g.key, "café");
        assert_eq!(g.indices, vec![3, 4]);
        assert!(matches!(
            g.aggregates.first(),
            Some((k, AggValue::Num(v))) if k == "score" && (*v - 5.0).abs() <= f64::EPSILON
        ));
    }
}
