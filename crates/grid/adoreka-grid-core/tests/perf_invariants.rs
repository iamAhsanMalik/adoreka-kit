//! Performance and correctness regression tests for `adoreka-grid-core`.

use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, DataProvider, Filter, FilterModel, FilterOp,
    GridQuery, LocalProvider, MultiSort, Sort,
};

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: usize,
    group: &'static str,
    name: String,
    score: f64,
}

static SORT_PROJ_CALLS: AtomicUsize = AtomicUsize::new(0);

#[test]
fn sort_extracts_keys_once_per_row() {
    SORT_PROJ_CALLS.store(0, Ordering::SeqCst);
    let rows: Rc<[Row]> = (0..10_000)
        .map(|i| Row {
            id: i,
            group: if i % 2 == 0 { "even" } else { "odd" },
            name: format!("row-{:05}", 10_000 - i),
            score: f64::from(u32::try_from(i % 100).unwrap_or(0)),
        })
        .collect::<Vec<_>>()
        .into();
    let cols = vec![
        ColumnDef::new("name").sortable(|r: &Row| {
            SORT_PROJ_CALLS.fetch_add(1, Ordering::Relaxed);
            r.name.clone()
        }),
        ColumnDef::new("score").sortable_num(|r: &Row| r.score),
    ];
    let query = GridQuery {
        sort: MultiSort::new().then(Sort::asc("name")),
        page_size: 25,
        ..GridQuery::default()
    };
    let page = LocalProvider::new(rows, &cols).query(&query);
    assert_eq!(page.total, 10_000);
    assert_eq!(page.rows[0].name, "row-00001");
    assert_eq!(
        SORT_PROJ_CALLS.load(Ordering::SeqCst),
        10_000,
        "Schwartzian transform must call sort projection exactly O(N) times"
    );
}

#[test]
fn compiled_filter_matches_all_ops_and_coercions() {
    let cases = [
        (Filter::equals("s", "hello"), CellValue::from("  Hello "), true),
        (Filter::not_equals("s", "hello"), CellValue::from("world"), true),
        (Filter::contains("s", "dio"), CellValue::from("Dioxus"), true),
        (Filter::starts_with("s", "ad"), CellValue::from("Adoreka"), true),
        (Filter::greater_than("n", "10"), CellValue::Number(12.5), true),
        (Filter::greater_or_equal("n", "10"), CellValue::Int(10), true),
        (Filter::less_than("n", "10"), CellValue::Number(9.9), true),
        (Filter::less_or_equal("n", "10"), CellValue::Number(10.0), true),
        (Filter::is_empty("s"), CellValue::from("   "), true),
        (Filter::is_not_empty("s"), CellValue::from("x"), true),
        (Filter::new("s", FilterOp::In, "alpha, beta"), CellValue::from("Beta"), true),
    ];
    for (filter, cell, expected) in cases {
        let compiled = filter.compile();
        assert_eq!(compiled.matches_value(&cell), expected, "compiled mismatch for {filter:?}");
        assert_eq!(filter.matches_value(&cell), expected, "filter mismatch for {filter:?}");
    }
    assert_eq!(FilterOp::GreaterOrEqual.label(), "≥");
    assert_eq!(FilterOp::NotEquals.label(), "≠");
}

#[test]
fn streaming_aggregates_grouping_and_facets() {
    let rows: Rc<[Row]> = vec![
        Row { id: 1, group: "core", name: "a".into(), score: 10.0 },
        Row { id: 2, group: "core", name: "b".into(), score: 20.0 },
        Row { id: 3, group: "ui", name: "c".into(), score: 30.0 },
    ]
    .into();
    let cols = vec![
        ColumnDef::new("group").sortable(|r: &Row| r.group.to_owned()),
        ColumnDef::new("score").sortable_num(|r: &Row| r.score),
    ];
    let query = GridQuery {
        filters: FilterModel::new(),
        aggregates: vec![
            ("score".into(), Aggregate::Sum),
            ("score".into(), Aggregate::Avg),
            ("score".into(), Aggregate::Min),
            ("score".into(), Aggregate::Max),
            ("score".into(), Aggregate::Count),
        ],
        page_size: 10,
        ..GridQuery::default()
    };
    let provider = LocalProvider::new(rows, &cols);
    let page = provider.query(&query);
    assert_eq!(page.aggregates[0].1, AggValue::Num(60.0));
    assert_eq!(page.aggregates[1].1, AggValue::Num(20.0));
    assert_eq!(page.aggregates[2].1, AggValue::Num(10.0));
    assert_eq!(page.aggregates[3].1, AggValue::Num(30.0));
    assert_eq!(page.aggregates[4].1, AggValue::Count(3));

    let groups = provider.grouped_indices(&query, "group");
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].key, "core");
    assert_eq!(groups[0].indices, vec![0, 1]);
    assert_eq!(groups[0].aggregates[0].1, AggValue::Num(30.0));

    let facets = provider.faceted_summary(&query, "score");
    assert_eq!(facets.min, Some(10.0));
    assert_eq!(facets.max, Some(30.0));
    assert_eq!(facets.unique_values.len(), 3);
}
