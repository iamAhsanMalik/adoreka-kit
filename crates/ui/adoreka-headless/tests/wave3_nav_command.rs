//! Wave 3B SSR and reactive tests for command, pagination, breadcrumb, and page header primitives.

use adoreka_headless::command_palette::{CommandItem, CommandPaletteFrame};
use adoreka_headless::page_header::{HeaderBreadcrumb, PageHeader};
use adoreka_headless::table_pagination::{TablePaginationBar, pagination_bounds};
use adoreka_headless::{breadcrumb, command, pagination};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_after_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn command_input_omits_activedescendant_when_empty_and_hides_empty_when_matched() {
    let matched_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                command::Root {
                    command::Input {}
                    command::List {
                        command::Item {
                            index: 0,
                            value: "open-doc",
                            label: "Open Document",
                            keywords: "file browse",
                            "Open Document"
                        }
                        command::Empty { "No results" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        matched_html.contains("aria-activedescendant=\""),
        "expected activedescendant for matched enabled item: {matched_html}"
    );
    assert!(
        !matched_html.contains("data-slot=\"command-empty\""),
        "expected command-empty to hide when items match: {matched_html}"
    );

    let no_items_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                command::Root {
                    command::Input {}
                    command::List {
                        command::Empty { "No results" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        !no_items_html.contains("aria-activedescendant="),
        "expected aria-activedescendant to be omitted with no active items: {no_items_html}"
    );
    assert!(
        no_items_html.contains("data-slot=\"command-empty\""),
        "expected command-empty to remain visible when no items match: {no_items_html}"
    );
}

#[test]
fn command_input_omits_activedescendant_when_only_disabled_items_match() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                command::Root {
                    command::Input {}
                    command::List {
                        command::Item { index: 0, value: "locked", disabled: true, "Locked" }
                        command::Empty { "No results" }
                    }
                }
            }
        }),
        3,
    );
    assert!(
        !html.contains("aria-activedescendant="),
        "expected no dangling activedescendant for disabled-only list: {html}"
    );
    assert!(
        !html.contains("data-slot=\"command-empty\""),
        "expected command-empty to hide when a visible (disabled) item exists: {html}"
    );
}

#[test]
fn command_query_reader_exposes_current_query() {
    #[component]
    fn QueryProbe() -> Element {
        let query = command::use_command_query();
        rsx! { span { "data-query": "{query}", "q:{query}" } }
    }

    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                command::Root {
                    command::Input {}
                    QueryProbe {}
                }
            }
        }),
        2,
    );
    assert!(html.contains("data-query=\"\""), "expected empty initial query: {html}");
}

#[test]
fn command_palette_renders_keys_and_filters_items() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                CommandPaletteFrame {
                    open: true,
                    items: vec![
                        CommandItem::new("save", "Save File", "File").keys(vec!["Ctrl", "S"]),
                        CommandItem::new("close", "Close Tab", "Window").shortcut("Ctrl+W"),
                    ],
                }
            }
        }),
        2,
    );
    assert!(html.contains("<kbd"), "expected <kbd> elements for keys: {html}");
    assert!(html.contains(">Ctrl</kbd>"), "expected Ctrl key label: {html}");
    assert!(html.contains(">S</kbd>"), "expected S key label: {html}");
    assert!(html.contains(">Ctrl+W</kbd>"), "expected formatted shortcut: {html}");
    assert!(html.contains("data-slot=\"command-palette\""), "expected dialog container: {html}");
}

#[test]
fn pagination_root_provides_context_and_supports_stateless_usage() {
    #[component]
    fn PageProbe() -> Element {
        let ctx = pagination::use_pagination();
        let summary = ctx.map_or_else(
            || "none".to_owned(),
            |c| format!("{}/{}", (c.page)(), (c.total_pages)().unwrap_or(0)),
        );
        rsx! { span { "data-probe": "{summary}", "{summary}" } }
    }

    let controlled_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                pagination::Root {
                    page: Some(3usize),
                    total_pages: Some(10usize),
                    PageProbe {}
                }
            }
        }),
        2,
    );
    assert!(
        controlled_html.contains("data-probe=\"3/10\""),
        "expected controlled pagination context: {controlled_html}"
    );

    let clamped_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                pagination::Root {
                    page: Some(99usize),
                    total_pages: Some(5usize),
                    PageProbe {}
                }
            }
        }),
        2,
    );
    assert!(
        clamped_html.contains("data-probe=\"5/5\""),
        "expected controlled page clamped to total_pages: {clamped_html}"
    );

    let stateless_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                pagination::Root {
                    pagination::Content {
                        pagination::Item { pagination::Link { active: true, "1" } }
                    }
                }
            }
        }),
        1,
    );
    assert!(
        stateless_html.contains("data-slot=\"pagination\"")
            && stateless_html.contains("aria-current=\"page\""),
        "expected stateless pagination compatibility: {stateless_html}"
    );
}

#[test]
fn table_pagination_includes_custom_page_size_and_guards_zero_bounds() {
    let custom_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                TablePaginationBar {
                    page: 1,
                    page_size: 20,
                    total_items: 100,
                    page_size_options: vec![10, 25, 50],
                }
            }
        }),
        1,
    );
    assert!(
        custom_html.contains("<option value=\"20\" selected=true>20</option>")
            || custom_html.contains("<option value=\"20\" selected=\"true\">20</option>"),
        "expected custom page_size option to be rendered and selected: {custom_html}"
    );

    assert_eq!(pagination_bounds(0, 0, 0), (1, 0, 0));
    assert_eq!(pagination_bounds(5, 0, 42), (1, 0, 0));
    assert_eq!(pagination_bounds(5, 10, 0), (1, 0, 0));

    let zero_size_html = render_after_ticks(
        VirtualDom::new(|| rsx! { TablePaginationBar { page: 1, page_size: 0, total_items: 42 } }),
        1,
    );
    assert!(zero_size_html.contains("42 items") && !zero_size_html.contains("0–0 of 42"));
    assert!(zero_size_html.contains("Page 1 of 1"));

    let zero_total_html = render_after_ticks(
        VirtualDom::new(|| rsx! { TablePaginationBar { page: 1, page_size: 10, total_items: 0 } }),
        1,
    );
    assert!(zero_total_html.contains("0 items"));
}

#[test]
fn breadcrumb_separator_defaults_to_slash_and_ellipsis_exposes_sr_label() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                breadcrumb::Root {
                    breadcrumb::List {
                        breadcrumb::Item { breadcrumb::Link { href: "/".to_owned(), "Home" } }
                        breadcrumb::Separator {}
                        breadcrumb::Item { breadcrumb::Ellipsis { label: "Hidden pages".to_owned() } }
                        breadcrumb::Separator { ">" }
                        breadcrumb::Item { breadcrumb::Page { "Current" } }
                    }
                }
            }
        }),
        1,
    );
    assert!(
        html.contains("data-slot=\"breadcrumb-separator\">/</li"),
        "expected default slash separator: {html}"
    );
    assert!(
        html.contains("data-slot=\"breadcrumb-separator\">&#62;</li")
            || html.contains("data-slot=\"breadcrumb-separator\">&gt;</li")
            || html.contains("data-slot=\"breadcrumb-separator\">></li"),
        "expected custom separator child: {html}"
    );

    let ellipsis_start = html.find("data-slot=\"breadcrumb-ellipsis\"").unwrap_or(0);
    let ellipsis_slice = html.get(ellipsis_start..).unwrap_or("");
    let aria_hidden_pos = ellipsis_slice.find("aria-hidden=\"true\"").unwrap_or(usize::MAX);
    let label_pos = ellipsis_slice.find("Hidden pages").unwrap_or(0);
    assert!(
        !ellipsis_slice.starts_with("data-slot=\"breadcrumb-ellipsis\" role=\"presentation\""),
        "ellipsis wrapper must not be role=presentation: {ellipsis_slice}"
    );
    assert!(
        aria_hidden_pos < label_pos && ellipsis_slice.contains(">...</span>"),
        "expected aria-hidden only on visual dots span, not around SR label: {ellipsis_slice}"
    );
}

#[test]
fn page_header_wires_safe_hrefs_and_blocks_unsafe_schemes() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                PageHeader {
                    title: "Settings",
                    breadcrumbs: vec![
                        HeaderBreadcrumb::new("home", "Home").href("/"),
                        HeaderBreadcrumb::new("bad-js", "BadJS").href("javascript:alert(1)"),
                        HeaderBreadcrumb::new("bad-proto", "BadProto").href("//evil.example/path"),
                        HeaderBreadcrumb::new("current", "Settings").href("/settings"),
                    ],
                }
            }
        }),
        1,
    );
    assert!(html.contains("<a href=\"/\""), "expected safe anchor href: {html}");
    assert!(!html.contains("javascript:"), "unsafe javascript scheme leaked: {html}");
    assert!(!html.contains("evil.example"), "unsafe protocol-relative href leaked: {html}");
    assert!(
        html.contains("aria-current=\"page\"") && !html.contains("href=\"/settings\""),
        "expected terminal crumb rendered as span with aria-current=page: {html}"
    );

    let spa_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                PageHeader {
                    title: "Workspace",
                    on_breadcrumb_navigate: |_| {},
                    breadcrumbs: vec![
                        HeaderBreadcrumb::new("home", "Home").href("/home"),
                        HeaderBreadcrumb::new("unsafe", "Unsafe").href("javascript:void(0)"),
                        HeaderBreadcrumb::new("leaf", "Leaf"),
                    ],
                }
            }
        }),
        1,
    );
    assert!(
        spa_html.contains("<a href=\"/home\""),
        "expected safe anchor with SPA handler: {spa_html}"
    );
    assert!(
        spa_html.contains("<button") && spa_html.contains("Unsafe"),
        "expected button fallback for unsafe href when on_breadcrumb_navigate is set: {spa_html}"
    );
    assert!(!spa_html.contains("javascript:"), "unsafe scheme leaked with SPA handler: {spa_html}");
}
