//! Integration tests for `DynamicRow` and keyed `ColumnDef` projections.

#![forbid(unsafe_code)]

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ClientSource, Combine, DataProvider, DataSource, DynamicRow,
    Filter, FilterModel, FilterOp, FilterStage, GridQuery, LocalProvider, QueryModel, QueryStage,
    Sort, dynamic_column_def, dynamic_search_text,
};

fn sample_rows() -> Vec<DynamicRow> {
    vec![
        DynamicRow::new(
            "r1",
            [
                ("name", CellValue::Text("Carol".into())),
                ("qty", CellValue::Int(12)),
                ("price", CellValue::Number(15.5)),
                ("active", CellValue::Bool(true)),
                ("region", CellValue::Text("EMEA".into())),
            ],
        ),
        DynamicRow::new(
            "r2",
            [
                ("name", CellValue::Text("alice".into())),
                ("qty", CellValue::Int(4)),
                ("price", CellValue::Number(42.0)),
                ("active", CellValue::Bool(false)),
                ("region", CellValue::Text("APAC".into())),
            ],
        ),
        DynamicRow::new(
            "r3",
            [
                ("name", CellValue::Text("Bob".into())),
                ("qty", CellValue::Int(8)),
                ("price", CellValue::Number(22.5)),
                ("active", CellValue::Bool(true)),
                ("region", CellValue::Text("EMEA".into())),
            ],
        ),
    ]
}

fn sample_cols() -> Vec<adoreka_grid_core::ColumnDef<DynamicRow>> {
    vec![
        dynamic_column_def("name"),
        dynamic_column_def("qty"),
        dynamic_column_def("price"),
        dynamic_column_def("active"),
        dynamic_column_def("region"),
    ]
}

#[test]
fn dynamic_row_sorting_and_pagination_via_client_source() {
    let source = ClientSource::new(sample_rows(), sample_cols());
    let asc = source.query(&QueryModel::new(2).with_sort(Sort::asc("name")));
    let ids: Vec<&str> = asc.rows.iter().map(DynamicRow::id).collect();
    assert_eq!(ids, vec!["r2", "r3"]);
    assert_eq!(asc.total, 3);
    assert_eq!(asc.page_count, 2);

    let desc_qty = source.query(&QueryModel::new(10).with_sort(Sort::desc("qty")));
    let desc_ids: Vec<&str> = desc_qty.rows.iter().map(DynamicRow::id).collect();
    assert_eq!(desc_ids, vec!["r1", "r3", "r2"]);
}

#[test]
fn dynamic_row_filtering_search_grouping_and_aggregates() {
    let rows = sample_rows();
    let cols = sample_cols();
    let rows_rc: std::rc::Rc<[DynamicRow]> = rows.clone().into();
    let provider = LocalProvider::new(rows_rc, &cols).search(dynamic_search_text);

    let query = GridQuery {
        search: "emea".into(),
        aggregates: vec![("qty".into(), Aggregate::Sum), ("price".into(), Aggregate::Avg)],
        ..GridQuery::default()
    };
    let page = provider.query(&query);
    assert_eq!(page.total, 2);
    assert_eq!(page.aggregates.len(), 2);
    match page.aggregates[0].1 {
        AggValue::Num(sum) => assert!((sum - 20.0).abs() < 1e-9),
        ref other => panic!("expected numeric sum, got {other:?}"),
    }
    match page.aggregates[1].1 {
        AggValue::Num(avg) => assert!((avg - 19.0).abs() < 1e-9),
        ref other => panic!("expected numeric average, got {other:?}"),
    }

    let filter_all = FilterModel {
        combine: Combine::All,
        filters: vec![
            Filter::new("active", FilterOp::Equals, "true"),
            Filter::new("price", FilterOp::GreaterThan, "20"),
        ],
    };
    let filtered = FilterStage::new(&filter_all).apply(rows.clone(), &cols);
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id(), "r3");

    let filter_any = FilterModel {
        combine: Combine::Any,
        filters: vec![
            Filter::new("region", FilterOp::Equals, "APAC"),
            Filter::new("name", FilterOp::Contains, "ob"),
        ],
    };
    let any_page =
        provider.query(&GridQuery { filters: filter_any.clone(), ..GridQuery::default() });
    let any_stage = FilterStage::new(&filter_any).apply(rows, &cols);
    assert_eq!(any_page.total, 2);
    assert_eq!(any_stage.len(), 2);

    let groups = provider.grouped_indices(&GridQuery::default(), "region");
    assert_eq!(groups.len(), 2);
}

#[test]
fn dynamic_row_accessors_handle_missing_and_empty_cells() {
    let row =
        DynamicRow::new("empty-1", [("note", CellValue::Empty), ("score", CellValue::Int(7))]);
    assert_eq!(row.value("missing"), CellValue::Empty);
    assert_eq!(row.text("note"), "");
    assert_eq!(row.text("missing"), "");
    assert!(row.as_f64("missing").is_none());
    match row.as_f64("score") {
        Some(val) => assert!((val - 7.0).abs() < 1e-9),
        None => panic!("expected numeric score"),
    }
    assert_eq!(row.search_string(), "7");
}

#[test]
fn dynamic_row_deduplicates_keys_last_write_wins_and_display_text_matches() {
    let row = DynamicRow::new(
        "dup-1",
        [
            ("name", CellValue::Text("First".into())),
            ("score", CellValue::Int(10)),
            ("name", CellValue::Text("Second".into())),
            ("flag", CellValue::Bool(true)),
            ("blank", CellValue::Empty),
        ],
    );
    assert_eq!(row.cells().len(), 4);
    assert_eq!(row.text("name"), "Second");
    assert_eq!(row.get("name"), Some(&CellValue::Text("Second".into())));
    assert_eq!(row.search_string(), "Second 10 true");
    assert_eq!(CellValue::Empty.display_text(), "");
    assert_eq!(CellValue::Int(10).display_text(), "10");
    assert_eq!(CellValue::Bool(true).display_text(), "true");
}

#[cfg(feature = "serde")]
#[test]
fn dynamic_row_serde_roundtrip() {
    let original = DynamicRow::new(
        "s1",
        [
            ("name", CellValue::Text("Delta".into())),
            ("count", CellValue::Int(42)),
            ("ratio", CellValue::Number(0.75)),
            ("flag", CellValue::Bool(true)),
            ("blank", CellValue::Empty),
        ],
    );
    let json = serde_json::to_string(&original).expect("serialize DynamicRow");
    let decoded: DynamicRow = serde_json::from_str(&json).expect("deserialize DynamicRow");
    assert_eq!(decoded, original);
}
