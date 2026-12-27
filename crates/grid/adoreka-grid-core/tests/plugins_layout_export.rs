//! Integration tests for plugins, `LocalProvider`, `GridLayout`, CSV export, and `GridDate`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use adoreka_grid_core::{
    AggValue, Aggregate, CellValue, ColumnDef, DataProvider, ExportData, ExportFormat, Filter,
    FilterModel, FilterOp, FilterStage, GridDate, GridLayout, GridQuery, LocalProvider, MultiSort,
    MultiSortStage, Pipeline, QueryModel, QueryStage, ResultSet, Sort, aggregate, csv_field,
    days_in_month, is_leap, project_export_data, step_month, to_csv,
};

#[derive(Clone, Debug, PartialEq)]
struct Row {
    dept: &'static str,
    name: &'static str,
    age: i64,
    note: Option<&'static str>,
}

fn data() -> Vec<Row> {
    vec![
        Row { dept: "eng", name: "Ann", age: 30, note: Some("lead") },
        Row { dept: "eng", name: "Bob", age: 30, note: None },
        Row { dept: "ops", name: "Cy", age: 18, note: Some("intern") },
        Row { dept: "ops", name: "Di", age: 40, note: None },
    ]
}

fn cols() -> Vec<ColumnDef<Row>> {
    vec![
        ColumnDef::new("dept").typed(|r: &Row| r.dept.into()),
        ColumnDef::new("name").typed(|r: &Row| r.name.into()),
        ColumnDef::new("age").typed(|r: &Row| CellValue::Int(r.age)),
        ColumnDef::new("note").typed(|r: &Row| r.note.map_or(CellValue::Empty, CellValue::from)),
    ]
}

fn names(rs: &ResultSet<Row>) -> Vec<&'static str> {
    rs.rows.iter().map(|r| r.name).collect()
}

#[test]
fn filter_operators_and_combinators() {
    let c = cols();
    let all = FilterModel::new()
        .with(Filter::equals("dept", "ops"))
        .with(Filter::greater_than("age", CellValue::Int(20)));
    assert_eq!(
        FilterStage::new(&all).apply(data(), &c).iter().map(|r| r.name).collect::<Vec<_>>(),
        ["Di"]
    );

    let any = FilterModel::new()
        .with(Filter::equals("name", "Ann"))
        .with(Filter::equals("name", "Cy"))
        .any();
    assert_eq!(FilterStage::new(&any).apply(data(), &c).len(), 2);

    let contains = FilterModel::new().with(Filter::contains("note", "LEAD"));
    assert_eq!(
        FilterStage::new(&contains).apply(data(), &c).iter().map(|r| r.name).collect::<Vec<_>>(),
        ["Ann"]
    );

    let in_set = FilterModel::new().with(Filter::one_of("dept", vec!["eng".into(), "hr".into()]));
    assert_eq!(
        FilterStage::new(&in_set).apply(data(), &c).iter().map(|r| r.name).collect::<Vec<_>>(),
        ["Ann", "Bob"]
    );
    let empty_in = FilterModel::new().with(Filter::one_of("dept", vec![]));
    assert_eq!(FilterStage::new(&empty_in).apply(data(), &c), [] as [Row; 0]);

    let empties = FilterModel::new().with(Filter::is_empty("note"));
    assert_eq!(
        FilterStage::new(&empties).apply(data(), &c).iter().map(|r| r.name).collect::<Vec<_>>(),
        ["Bob", "Di"]
    );

    let missing = FilterModel::new().with(Filter::equals("missing", "x"));
    assert_eq!(FilterStage::new(&missing).apply(data(), &c).len(), 4);
}

#[test]
fn blank_text_and_string_operand_filter_compatibility() {
    #[derive(Clone)]
    struct Doc {
        name: &'static str,
        file: &'static str,
        price: f64,
    }
    let docs = vec![
        Doc { name: "a", file: "x.mp3", price: 10.0 },
        Doc { name: "b", file: "", price: 15.0 },
        Doc { name: "c", file: "   ", price: 30.0 },
        Doc { name: "d", file: "y.mp4", price: 5.0 },
    ];
    let c = vec![
        ColumnDef::new("file").sortable(|d: &Doc| d.file.to_string()),
        ColumnDef::new("price").sortable_num(|d: &Doc| d.price),
    ];
    let present = FilterModel::new().with(Filter::is_not_empty("file"));
    assert_eq!(
        FilterStage::new(&present)
            .apply(docs.clone(), &c)
            .iter()
            .map(|d| d.name)
            .collect::<Vec<_>>(),
        ["a", "d"]
    );
    let absent = FilterModel::new().with(Filter::is_empty("file"));
    assert_eq!(
        FilterStage::new(&absent)
            .apply(docs.clone(), &c)
            .iter()
            .map(|d| d.name)
            .collect::<Vec<_>>(),
        ["b", "c"]
    );
    let ge_str = FilterModel::new().with(Filter::new("price", FilterOp::GreaterOrEqual, "15"));
    assert_eq!(
        FilterStage::new(&ge_str)
            .apply(docs.clone(), &c)
            .iter()
            .map(|d| d.name)
            .collect::<Vec<_>>(),
        ["b", "c"]
    );
    let csv_in = FilterModel::new().with(Filter::new("file", FilterOp::In, "x.mp3, y.mp4"));
    assert_eq!(
        FilterStage::new(&csv_in).apply(docs, &c).iter().map(|d| d.name).collect::<Vec<_>>(),
        ["a", "d"]
    );
}

#[test]
fn legacy_fallback_multisort_pipeline_and_aggregates() {
    let legacy = vec![
        ColumnDef::new("name").sortable(|r: &Row| r.name.to_string()),
        ColumnDef::new("age").sortable_num(|r: &Row| f64::from(i32::try_from(r.age).unwrap_or(0))),
    ];
    let fm = FilterModel::new().with(Filter::greater_than("age", CellValue::Number(20.0)));
    assert_eq!(FilterStage::new(&fm).apply(data(), &legacy).len(), 3);
    let ms_name = MultiSort::new().then(Sort::asc("name"));
    let sorted = MultiSortStage::new(&ms_name).apply(data(), &legacy);
    assert_eq!(sorted.iter().map(|r| r.name).collect::<Vec<_>>(), ["Ann", "Bob", "Cy", "Di"]);

    let c = cols();
    let ms = MultiSort::new().then(Sort::asc("dept")).then(Sort::desc("age"));
    let ordered: Vec<_> =
        MultiSortStage::new(&ms).apply(data(), &c).into_iter().map(|r| (r.dept, r.age)).collect();
    assert_eq!(ordered, [("eng", 30), ("eng", 30), ("ops", 40), ("ops", 18)]);

    let filter = FilterModel::new().with(Filter::greater_than("age", CellValue::Int(20)));
    let desc_age = MultiSort::new().then(Sort::desc("age"));
    let out = Pipeline::new(data(), &c)
        .search(|r: &Row| r.name.to_string())
        .stage(FilterStage::new(&filter))
        .stage(MultiSortStage::new(&desc_age))
        .run(&QueryModel::new(10));
    assert_eq!(out.total, 3);
    assert_eq!(names(&out), ["Di", "Ann", "Bob"]);

    let search_out = Pipeline::new(data(), &c)
        .search(|r: &Row| r.dept.to_string())
        .run(&QueryModel::new(10).with_search("eng"));
    assert_eq!(search_out.total, 2);

    let all_rows = data();
    assert_eq!(aggregate(&all_rows, &c, "age", Aggregate::Sum).display(), "118");
    assert_eq!(aggregate(&all_rows, &c, "age", Aggregate::Avg).display(), "29.50");
    assert_eq!(aggregate(&all_rows, &c, "age", Aggregate::Min), AggValue::Num(18.0));
    assert_eq!(aggregate(&all_rows, &c, "age", Aggregate::Max), AggValue::Num(40.0));
    assert_eq!(aggregate(&all_rows, &c, "age", Aggregate::Count), AggValue::Count(4));
    assert_eq!(aggregate(&all_rows, &c, "name", Aggregate::Sum), AggValue::Empty);
    assert_eq!(aggregate(&all_rows, &c, "name", Aggregate::Count), AggValue::Count(4));

    let kept =
        Pipeline::new(all_rows, &c).stage(FilterStage::new(&filter)).filtered(&QueryModel::new(10));
    assert_eq!(aggregate(&kept, &c, "age", Aggregate::Sum), AggValue::Num(100.0));
    assert_eq!(aggregate(&kept, &c, "age", Aggregate::Count), AggValue::Count(3));
}

#[test]
fn local_provider_indices_aggregates_and_shared_rc() {
    let shared: Rc<[Row]> = Rc::from(data());
    let c = cols();
    let p1 = LocalProvider::new(Rc::clone(&shared), &c).search(|r| r.name.to_string());
    let p2 = LocalProvider::new(Rc::clone(&shared), &c);
    assert_eq!(Rc::strong_count(&shared), 3);

    let mut q = GridQuery::new(2);
    q.sort = MultiSort::new().then(Sort::asc("name"));
    let page0 = p1.query(&q);
    assert_eq!((page0.total, page0.page_count), (4, 2));
    assert_eq!(page0.rows.iter().map(|r| r.name).collect::<Vec<_>>(), ["Ann", "Bob"]);

    let mut fq = GridQuery::new(1);
    fq.filters = FilterModel::new().with(Filter::greater_than("age", CellValue::Int(20)));
    fq.sort = MultiSort::new().then(Sort::desc("age"));
    fq.aggregates = vec![("age".into(), Aggregate::Sum), ("name".into(), Aggregate::Count)];
    let filtered = p2.query(&fq);
    assert_eq!(filtered.total, 3);
    assert_eq!(filtered.rows.len(), 1);
    assert_eq!(filtered.rows[0].name, "Di");
    assert_eq!(filtered.aggregates[0], ("age".to_string(), AggValue::Num(100.0)));
    assert_eq!(filtered.aggregates[1], ("name".to_string(), AggValue::Count(3)));
    assert_eq!(p2.filtered_indices(&fq), vec![3, 0, 1]);
}

#[cfg(feature = "serde")]
#[test]
fn filter_model_and_grid_query_round_trip_json() {
    let fm = FilterModel::new()
        .with(Filter::contains("name", "an"))
        .with(Filter::greater_than("age", CellValue::Int(18)))
        .any();
    let fm_json = serde_json::to_string(&fm).unwrap();
    assert_eq!(serde_json::from_str::<FilterModel>(&fm_json).unwrap(), fm);

    let mut q = GridQuery::new(20);
    q.search = "ops".into();
    q.filters = fm;
    q.sort = MultiSort::new().then(Sort::desc("age"));
    q.aggregates = vec![("age".into(), Aggregate::Avg)];
    let q_json = serde_json::to_string(&q).unwrap();
    assert_eq!(serde_json::from_str::<GridQuery>(&q_json).unwrap(), q);
}

#[test]
fn grid_layout_encode_decode_and_mutations() {
    let hidden = HashSet::from(["email", "notes"]);
    let pinned = HashSet::from(["name"]);
    let widths = HashMap::from([("name", 220.0), ("score", 96.5), ("bad", -5.0)]);
    let mut layout = GridLayout::from_maps(&hidden, &pinned, &widths);
    assert!(layout.is_hidden("email"));
    assert!(layout.is_pinned("name"));
    assert_eq!(layout.width_of("bad"), None);
    assert_eq!(GridLayout::decode(&layout.encode()), layout);

    layout.toggle_hidden("email");
    assert!(!layout.is_hidden("email"));
    layout.toggle_pin("score");
    assert!(layout.is_pinned("score"));
    layout.set_width("score", f64::NAN);
    layout.set_width("score", 0.0);
    assert!((layout.width_of("score").unwrap_or(0.0) - 96.5).abs() < 1e-9);
    layout.set_width("score", 140.0);
    assert!((layout.width_of("score").unwrap_or(0.0) - 140.0).abs() < 1e-9);
    layout.clear_width("score");
    assert_eq!(layout.width_of("score"), None);
}

#[test]
fn csv_export_rfc4180_and_metadata() {
    assert_eq!(ExportFormat::Csv.extension(), "csv");
    assert_eq!(ExportFormat::Csv.mime(), "text/csv");
    assert_eq!(ExportFormat::Xlsx.extension(), "xlsx");
    assert_eq!(ExportFormat::Pdf.extension(), "pdf");
    assert_eq!(csv_field("a,b"), "\"a,b\"");
    assert_eq!(csv_field("a\"b"), "\"a\"\"b\"");
    assert_eq!(csv_field("a\nb"), "\"a\nb\"");

    let rows = data();
    let exported: ExportData =
        project_export_data("Team", vec!["Name".into(), "Dept".into()], &rows[..2], |r| {
            vec![r.name.into(), r.dept.into()]
        });
    assert_eq!(exported.title, "Team");
    assert_eq!(to_csv(&exported), "Name,Dept\nAnn,eng\nBob,eng\n");
}

#[test]
fn grid_date_calendar_math() {
    assert!(is_leap(2000));
    assert!(is_leap(2024));
    assert!(!is_leap(1900));
    assert!(!is_leap(2025));
    assert_eq!(days_in_month(2024, 2), 29);
    assert_eq!(days_in_month(2025, 2), 28);
    assert_eq!(GridDate::parse("2025-02-29"), None);
    let d = GridDate::parse("2024-02-28").unwrap();
    assert_eq!(d.add_days(1).iso(), "2024-02-29");
    assert_eq!(d.add_days(2).iso(), "2024-03-01");
    assert_eq!(GridDate::new(1970, 1, 1).weekday(), 4);
    assert_eq!(step_month(2026, 1, -1), (2025, 12));
    assert_eq!(step_month(2026, 12, 1), (2027, 1));
}
