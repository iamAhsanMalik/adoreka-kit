//! Integration tests for `adoreka-grid-core` query pipeline, `CellValue`, and `GridState`.

use std::cmp::Ordering;

use adoreka_grid_core::{
    CellValue, ClientSource, ColumnDef, DataSource, GridState, QueryModel, RemoteSource, ResultSet,
    Sort, ViewMode,
};

#[derive(Clone, Debug, PartialEq)]
struct Member {
    name: String,
    email: String,
    score: f64,
}

fn member(name: &str, email: &str, score: f64) -> Member {
    Member { name: name.into(), email: email.into(), score }
}

fn dataset() -> Vec<Member> {
    vec![
        member("Carol", "carol@acme.com", 30.0),
        member("alice", "alice@acme.com", 10.0),
        member("Bob", "bob@globex.com", 20.0),
        member("Dave", "dave@acme.com", 5.0),
    ]
}

fn columns() -> Vec<ColumnDef<Member>> {
    vec![
        ColumnDef::new("name").sortable(|r| r.name.clone()),
        ColumnDef::new("score").sortable_num(|r| r.score),
    ]
}

fn source() -> ClientSource<Member> {
    ClientSource::new(dataset(), columns()).searchable(|r| format!("{} {}", r.name, r.email))
}

fn names(rs: &ResultSet<Member>) -> Vec<String> {
    rs.rows.iter().map(|r| r.name.clone()).collect()
}

#[test]
fn no_ops_returns_first_page_in_source_order() {
    let rs = source().query(&QueryModel::new(10));
    assert_eq!(names(&rs), ["Carol", "alice", "Bob", "Dave"]);
    assert_eq!(rs.total, 4);
    assert_eq!(rs.page, 0);
    assert_eq!(rs.page_count, 1);
}

#[test]
fn search_is_case_insensitive_substring_over_projection() {
    let rs = source().query(&QueryModel::new(10).with_search("ACME"));
    assert_eq!(names(&rs), ["Carol", "alice", "Dave"]);
    assert_eq!(rs.total, 3);
    let rs = source().query(&QueryModel::new(10).with_search("bo"));
    assert_eq!(names(&rs), ["Bob"]);
}

#[test]
fn empty_search_is_a_no_op() {
    let rs = source().query(&QueryModel::new(10).with_search("   "));
    assert_eq!(rs.total, 4);
}

#[test]
fn search_ignored_when_no_projection() {
    let src = ClientSource::new(dataset(), columns());
    let rs = src.query(&QueryModel::new(10).with_search("acme"));
    assert_eq!(rs.total, 4);
}

#[test]
fn string_sort_is_case_insensitive_and_reversible() {
    let asc = source().query(&QueryModel::new(10).with_sort(Sort::asc("name")));
    assert_eq!(names(&asc), ["alice", "Bob", "Carol", "Dave"]);
    let desc = source().query(&QueryModel::new(10).with_sort(Sort::desc("name")));
    assert_eq!(names(&desc), ["Dave", "Carol", "Bob", "alice"]);
}

#[test]
fn numeric_sort_wins_over_string_and_orders_by_value() {
    let asc = source().query(&QueryModel::new(10).with_sort(Sort::asc("score")));
    assert_eq!(names(&asc), ["Dave", "alice", "Bob", "Carol"]);
    let desc = source().query(&QueryModel::new(10).with_sort(Sort::desc("score")));
    assert_eq!(names(&desc), ["Carol", "Bob", "alice", "Dave"]);
}

#[test]
fn unknown_sort_key_is_a_no_op() {
    let rs = source().query(&QueryModel::new(10).with_sort(Sort::asc("nope")));
    assert_eq!(names(&rs), ["Carol", "alice", "Bob", "Dave"]);
}

#[test]
fn pagination_windows_and_clamps() {
    let q = QueryModel::new(2).with_sort(Sort::asc("name"));
    let p0 = source().query(&q.clone().with_page(0));
    assert_eq!(names(&p0), ["alice", "Bob"]);
    assert_eq!((p0.page, p0.page_count, p0.total), (0, 2, 4));
    let p1 = source().query(&q.clone().with_page(1));
    assert_eq!(names(&p1), ["Carol", "Dave"]);
    let p9 = source().query(&q.with_page(9));
    assert_eq!(p9.page, 1);
    assert_eq!(names(&p9), ["Carol", "Dave"]);
}

#[test]
fn page_size_zero_is_clamped_to_one() {
    let mut q = QueryModel::new(0);
    q.page_size = 0;
    let rs = source().query(&q);
    assert_eq!(rs.rows.len(), 1);
    assert_eq!(rs.page_count, 4);
}

#[test]
fn empty_source_is_one_empty_page() {
    let src = ClientSource::new(Vec::<Member>::new(), columns());
    let rs = src.query(&QueryModel::new(10));
    assert_eq!(rs.total, 0);
    assert_eq!(rs.page_count, 1);
    assert_eq!(rs.from_index(10), 0);
    assert_eq!(rs.to_index(10), 0);
}

#[test]
fn from_to_index_match_showing_x_to_y() {
    let q = QueryModel::new(2).with_page(1).with_sort(Sort::asc("name"));
    let rs = source().query(&q);
    assert_eq!(rs.from_index(2), 3);
    assert_eq!(rs.to_index(2), 4);
}

#[test]
fn cellvalue_text_unicode_and_numeric_ordering() {
    assert_eq!(CellValue::from("alice").cmp(&CellValue::from("Bob")), Ordering::Less);
    assert_eq!(CellValue::from("Bob").cmp(&CellValue::from("bob")), Ordering::Equal);
    assert_eq!(CellValue::from("Éclair").cmp(&CellValue::from("éclair")), Ordering::Equal);
    assert_eq!(CellValue::Int(10).cmp(&CellValue::Number(10.5)), Ordering::Less);
    assert_eq!(CellValue::Number(2.0).cmp(&CellValue::Int(2)), Ordering::Equal);
}

#[test]
fn cellvalue_nan_empty_and_mixed_total_order() {
    let nan = CellValue::Number(f64::NAN);
    assert_eq!(nan.cmp(&CellValue::Number(1.0)), Ordering::Greater);
    assert_eq!(CellValue::Number(1.0).cmp(&nan), Ordering::Less);
    assert_eq!(nan.cmp(&CellValue::Number(f64::NAN)), Ordering::Equal);
    let mut vals = vec![CellValue::Number(3.0), nan.clone(), CellValue::Number(1.0)];
    vals.sort();
    assert_eq!(vals, vec![CellValue::Number(1.0), CellValue::Number(3.0), nan]);

    let mut mixed = [CellValue::from("z"), CellValue::Empty, CellValue::Int(5)];
    mixed.sort();
    assert_eq!(mixed[0], CellValue::Empty);

    let mut ranks = vec![CellValue::from("a"), CellValue::Bool(true), CellValue::Int(1)];
    ranks.sort();
    assert_eq!(ranks, vec![CellValue::Bool(true), CellValue::Int(1), CellValue::from("a")]);
}

#[test]
fn typed_value_sort_matches_legacy_and_wins_precedence() {
    let typed_cols = vec![ColumnDef::new("name").typed(|r: &Member| r.name.as_str().into())];
    let src = ClientSource::new(dataset(), typed_cols);
    let asc = src.query(&QueryModel::new(10).with_sort(Sort::asc("name")));
    assert_eq!(names(&asc), ["alice", "Bob", "Carol", "Dave"]);
    let desc = src.query(&QueryModel::new(10).with_sort(Sort::desc("name")));
    assert_eq!(names(&desc), ["Dave", "Carol", "Bob", "alice"]);

    let mixed_cols = vec![ColumnDef {
        key: "mixed".into(),
        value: Some(|r: &Member| CellValue::Number(r.score)),
        keyed_value: None,
        sort_key: Some(|r: &Member| r.name.clone()),
        sort_num: None,
    }];
    let mixed_src = ClientSource::new(dataset(), mixed_cols);
    let mixed_asc = mixed_src.query(&QueryModel::new(10).with_sort(Sort::asc("mixed")));
    assert_eq!(names(&mixed_asc), ["Dave", "alice", "Bob", "Carol"]);
}

#[test]
fn remote_source_and_object_safety() {
    let server = source();
    let remote = RemoteSource::new(move |m: &QueryModel| server.query(m));
    let rs = remote.query(&QueryModel::new(2).with_search("acme").with_sort(Sort::asc("name")));
    assert_eq!(rs.total, 3);
    assert_eq!(names(&rs), ["alice", "Carol"]);
    assert_eq!(rs.page_count, 2);

    let client: Box<dyn DataSource<Member>> = Box::new(source());
    assert_eq!(client.query(&QueryModel::new(10)).total, 4);
}

#[cfg(feature = "serde")]
#[test]
fn query_model_and_cellvalue_round_trip_json() {
    let q = QueryModel::new(25).with_search("acme").with_sort(Sort::desc("name")).with_page(2);
    let json = serde_json::to_string(&q).unwrap();
    let back: QueryModel = serde_json::from_str(&json).unwrap();
    assert_eq!(back, q);
    assert_eq!(back.sort.as_ref().unwrap().key(), "name");

    for val in [
        CellValue::Empty,
        CellValue::Bool(true),
        CellValue::Int(-7),
        CellValue::Number(3.5),
        CellValue::from("hi"),
    ] {
        let encoded = serde_json::to_string(&val).unwrap();
        let decoded: CellValue = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, val);
    }
}

#[test]
fn grid_state_sort_cycle_and_clear_preserve_state() {
    let mut s = GridState::new(10, false);
    s.set_search("alpha");
    s.toggle_row("row-1");
    s.set_page(3);
    s.toggle_sort("name");
    assert_eq!(s.sort(), Some(Sort::asc("name")));
    assert_eq!(s.sort_dir_for("name"), Some(true));
    assert_eq!(s.sort_dir_for("score"), None);
    assert_eq!(s.page(), 0);
    s.toggle_sort("name");
    assert_eq!(s.sort(), Some(Sort::desc("name")));
    s.toggle_sort("score");
    assert_eq!(s.sort(), Some(Sort::asc("score")));
    s.toggle_sort("score");
    s.toggle_sort("score");
    assert_eq!(s.sort(), None);

    s.toggle_sort("name");
    s.set_page(2);
    s.clear_sort();
    assert!(s.sort().is_none());
    assert_eq!(s.page(), 0);
    assert_eq!(s.search(), "alpha");
    assert!(s.is_selected("row-1"));
}

#[test]
fn grid_state_search_paging_and_view_mode() {
    let mut s = GridState::new(0, true);
    assert_eq!(s.page_size(), 1);
    assert_eq!(s.view(), ViewMode::Card);
    assert!(s.view().is_card());
    s.set_view(ViewMode::List);
    assert!(!s.view().is_card());

    s.set_page(5);
    s.set_search("acme");
    assert_eq!(s.page(), 0);
    s.set_page(5);
    s.set_page_size(25);
    assert_eq!((s.page(), s.page_size()), (0, 25));
    s.set_page_size(0);
    assert_eq!(s.page_size(), 1);
    s.set_page(5);
    s.clear_search();
    assert_eq!((s.page(), s.search()), (0, ""));

    s.prev_page();
    assert_eq!(s.page(), 0);
    s.next_page(3);
    s.next_page(3);
    s.next_page(3);
    assert_eq!(s.page(), 2);
    s.prev_page();
    assert_eq!(s.page(), 1);
}

#[test]
fn grid_state_row_and_page_selection() {
    let mut s = GridState::new(10, false);
    assert!(!s.is_selected("a"));
    s.toggle_row("a");
    assert!(s.is_selected("a"));
    assert_eq!(s.selection_count(), 1);
    assert_eq!(s.selected_ids(), vec!["a".to_string()]);
    s.toggle_row("a");
    assert_eq!(s.selection_count(), 0);

    let page = vec!["a".to_string(), "b".to_string(), "c".to_string()];
    assert!(!s.is_page_selected(&[]));
    assert!(!s.is_page_selected(&page));
    s.toggle_page(&page);
    assert!(s.is_page_selected(&page));
    assert_eq!(s.selection_count(), 3);
    s.toggle_page(&page);
    assert_eq!(s.selection_count(), 0);

    s.toggle_row("b");
    let small = vec!["a".to_string(), "b".to_string()];
    s.toggle_page(&small);
    assert!(s.is_selected("a") && s.is_selected("b"));
    s.clear_selection();
    assert_eq!(s.selection_count(), 0);
}
