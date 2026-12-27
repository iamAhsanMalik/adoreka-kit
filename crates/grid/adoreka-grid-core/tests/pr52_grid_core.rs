//! Regression and performance-invariant tests for PR #52 (`adoreka-grid-core`).

use std::rc::Rc;

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, DataSource, GridDate, GridQuery, GridState,
    LocalProvider, QueryModel, ResultSet, Sort, ViewMode,
};

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: usize,
    group: &'static str,
    score: f64,
}

#[test]
fn client_source_preserves_descending_tie_stability_matching_local_provider() {
    let rows = vec![
        Row { id: 1, group: "A", score: 20.0 },
        Row { id: 2, group: "B", score: 10.0 },
        Row { id: 3, group: "A", score: 20.0 },
        Row { id: 4, group: "B", score: 30.0 },
        Row { id: 5, group: "A", score: 20.0 },
    ];
    let cols = vec![ColumnDef::new("score").sortable_num(|r: &Row| r.score)];

    let client = adoreka_grid_core::ClientSource::new(rows.clone(), cols.clone());
    let model = QueryModel::new(10).with_sort(Sort::desc("score"));
    let client_ids: Vec<usize> = client.query(&model).rows.into_iter().map(|r| r.id).collect();

    let local = LocalProvider::new(Rc::from(rows), &cols);
    let mut query = GridQuery::new(10);
    query.sort = adoreka_grid_core::MultiSort::new().then(Sort::desc("score"));
    let local_ids: Vec<usize> = adoreka_grid_core::DataProvider::query(&local, &query)
        .rows
        .into_iter()
        .map(|r| r.id)
        .collect();

    // Ties at score 20.0 must stay in original order (1, 3, 5) even when sorting descending.
    assert_eq!(client_ids, vec![4, 1, 3, 5, 2]);
    assert_eq!(client_ids, local_ids);
}

#[test]
fn overflow_safe_pagination_and_date_arithmetic() {
    let mut state = GridState::new(10, false);
    state.set_page(usize::MAX);
    state.next_page(usize::MAX);
    assert_eq!(state.page(), usize::MAX);

    let rs: ResultSet<u8> =
        ResultSet { rows: vec![1, 2], total: 5, page: usize::MAX, page_count: 1 };
    assert_eq!(rs.from_index(10), usize::MAX);
    assert_eq!(rs.to_index(10), 5);

    let date = GridDate::new(2025, 1, 1);
    let max_date = date.add_days(i64::MAX);
    assert_eq!(max_date.year, i32::MAX);
    let _ = max_date.weekday();

    let min_date = date.add_days(i64::MIN);
    assert_eq!(min_date.year, i32::MIN);
    let _ = min_date.weekday();
}

#[test]
fn column_def_implements_debug() {
    let col: ColumnDef<Row> = ColumnDef::new("score")
        .typed(|r: &Row| CellValue::Number(r.score))
        .sortable_num(|r| r.score);
    let formatted = format!("{col:?}");
    assert!(formatted.contains("ColumnDef"));
    assert!(formatted.contains("score"));
    assert!(formatted.contains("<fn>"));
}

#[test]
fn local_provider_grouped_indices_preserves_order_and_aggregates() {
    let rows: Rc<[Row]> = vec![
        Row { id: 1, group: "Ops", score: 10.0 },
        Row { id: 2, group: "Eng", score: 25.0 },
        Row { id: 3, group: "Ops", score: 30.0 },
        Row { id: 4, group: "Sales", score: 15.0 },
        Row { id: 5, group: "Eng", score: 35.0 },
    ]
    .into();
    let cols = [
        ColumnDef::new("group").sortable(|r: &Row| r.group.to_string()),
        ColumnDef::new("score").sortable_num(|r: &Row| r.score),
    ];
    let provider = LocalProvider::new(rows, &cols);
    let mut query = GridQuery::new(10);
    query.aggregates = vec![("score".to_string(), Aggregate::Sum)];

    let groups = provider.grouped_indices(&query, "group");
    assert_eq!(groups.len(), 3);
    assert_eq!(groups[0].key, "Ops");
    assert_eq!(groups[0].indices, vec![0, 2]);
    assert_eq!(groups[0].aggregates, vec![("score".to_string(), AggValue::Num(40.0))]);
    assert_eq!(groups[1].key, "Eng");
    assert_eq!(groups[1].indices, vec![1, 4]);
    assert_eq!(groups[1].aggregates, vec![("score".to_string(), AggValue::Num(60.0))]);
    assert_eq!(groups[2].key, "Sales");
    assert_eq!(groups[2].indices, vec![3]);
    assert_eq!(groups[2].aggregates, vec![("score".to_string(), AggValue::Num(15.0))]);
}

#[cfg(feature = "serde")]
#[test]
fn view_mode_serde_roundtrip() {
    for mode in [ViewMode::List, ViewMode::Card] {
        let json = serde_json::to_string(&mode).expect("serialize ViewMode");
        let parsed: ViewMode = serde_json::from_str(&json).expect("deserialize ViewMode");
        assert_eq!(parsed, mode);
    }
}

#[cfg(not(feature = "serde"))]
#[test]
fn view_mode_default_is_list() {
    assert_eq!(ViewMode::default(), ViewMode::List);
    assert!(ViewMode::Card.is_card());
}
