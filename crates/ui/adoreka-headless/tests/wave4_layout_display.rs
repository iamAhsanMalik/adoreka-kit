//! Wave 4A regression tests for layout, navigation, and display primitives.

use std::collections::HashSet;

use adoreka_headless::primitives::language_switcher::LanguageOption;
use adoreka_headless::primitives::{
    app_shell, carousel, code_block, grid_layout, image, language_switcher, list, stat_card,
    status_bar, topbar_frame, tree_view,
};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn tree_view_leaf_omits_aria_expanded_and_nested_button() {
    #[component]
    fn TreeApp() -> Element {
        let expanded = HashSet::from(["src".to_owned()]);
        rsx! {
            tree_view::Root {
                default_expanded: expanded,
                tree_view::Item {
                    id: "src",
                    level: 1,
                    tree_view::Trigger { "src" }
                    tree_view::Content {
                        tree_view::Item {
                            id: "lib",
                            level: 2,
                            tree_view::Trigger { "lib.rs" }
                        }
                    }
                }
            }
        }
    }

    let html = render_with_effects(TreeApp);
    assert!(html.contains("role=\"tree\""));
    assert!(html.contains("aria-expanded=\"true\""));
    let lib_pos = html.find("lib.rs").expect("leaf node rendered");
    let lib_chunk =
        &html[html[..lib_pos].rfind("role=\"treeitem\"").expect("leaf treeitem")..lib_pos];
    assert!(!lib_chunk.contains("aria-expanded"), "leaf must omit aria-expanded: {lib_chunk}");
    assert!(!html.contains("<button"), "treeitem must not nest button: {html}");
    assert!(html.contains("tabindex=\"0\""), "roving tabindex must assign a tab stop: {html}");
}

#[test]
fn tree_view_collapsed_branch_emits_aria_expanded_false() {
    #[component]
    fn CollapsedBranchApp() -> Element {
        rsx! {
            tree_view::Root {
                tree_view::Item {
                    id: "src",
                    level: 1,
                    tree_view::Trigger { "src" }
                    tree_view::Content {
                        tree_view::Item {
                            id: "lib",
                            level: 2,
                            tree_view::Trigger { "lib.rs" }
                        }
                    }
                }
            }
        }
    }

    let html = render_with_effects(CollapsedBranchApp);
    assert!(
        html.contains("aria-expanded=\"false\""),
        "collapsed branch must emit aria-expanded=\"false\": {html}"
    );
}

#[test]
fn status_bar_footer_omits_role_status() {
    #[component]
    fn StatusBarApp() -> Element {
        rsx! {
            status_bar::Root {
                aria_label: "Workspace status".to_owned(),
                status_bar::Section {
                    status_bar::Item { "main" }
                }
            }
        }
    }

    let html = render_with_effects(StatusBarApp);
    assert!(html.contains("<footer"));
    assert!(html.contains("data-slot=\"status-bar\""));
    assert!(html.contains("aria-label=\"Workspace status\""));
    assert!(!html.contains("role=\"status\""), "status bar footer must omit role=status: {html}");
}

#[test]
fn stat_card_filters_non_finite_sparkline_values() {
    let pts = stat_card::sparkline_polyline_points(
        &[f64::NAN, 10.0, f64::INFINITY, 20.0, f64::NEG_INFINITY, 30.0],
        96.0,
        28.0,
    );
    assert_ne!(pts, "");
    assert!(!pts.contains("NaN"));
    assert!(!pts.contains("inf"));

    let empty = stat_card::sparkline_polyline_points(&[f64::NAN, 10.0, f64::INFINITY], 96.0, 28.0);
    assert_eq!(empty, "");

    let extreme = stat_card::sparkline_polyline_points(&[-1e308, 1e308], 96.0, 28.0);
    assert!(!extreme.contains("NaN") && !extreme.contains("inf"));

    #[component]
    fn CardApp() -> Element {
        rsx! {
            stat_card::StatCard {
                label: "Throughput".to_owned(),
                value: "1.2k/s".to_owned(),
                sparkline: vec![f64::NAN, f64::INFINITY],
            }
        }
    }
    let html = render_with_effects(CardApp);
    assert!(!html.contains("data-slot=\"stat-card-sparkline\""));
    assert!(!html.contains("NaN"));
}

#[test]
fn language_switcher_emits_lang_attr_and_unicode_filters() {
    let opts = vec![
        LanguageOption::new("fr", "French", "Français"),
        LanguageOption::new("de", "German", "Übersetzt"),
        LanguageOption::new("ur", "Urdu", "اردو").rtl(true),
    ];
    let matched = language_switcher::filter_languages(&opts, "übe");
    assert_eq!(matched.len(), 1);
    assert_eq!(matched.first().map(|o| o.code.as_str()), Some("de"));

    #[component]
    fn SwitcherApp() -> Element {
        rsx! {
            language_switcher::LanguageSwitcher {
                value: "fr".to_owned(),
                default_open: true,
                options: vec![
                    LanguageOption::new("fr", "French", "Français"),
                    LanguageOption::new("ur", "Urdu", "اردو").rtl(true),
                ],
            }
        }
    }

    let html = render_with_effects(SwitcherApp);
    assert!(html.contains("lang=\"fr\""), "missing lang=fr in: {html}");
    assert!(html.contains("lang=\"ur\""), "missing lang=ur in: {html}");
}

#[test]
fn code_block_sets_tabindex_and_preserves_newlines() {
    #[component]
    fn CodeApp() -> Element {
        rsx! {
            code_block::CodeBlock {
                code: "fn main() {\n    let x = 1;\n}".to_owned(),
                language: Some("rust".to_owned()),
                show_line_numbers: true,
            }
        }
    }

    let html = render_with_effects(CodeApp);
    assert!(html.contains("<pre") && html.contains("tabindex=\"0\""), "missing tabindex=0: {html}");
    assert!(html.contains('\n'), "line-numbered code block must preserve newlines: {html}");
}

#[test]
fn image_empty_src_transitions_to_error_without_img() {
    #[component]
    fn EmptyImgApp() -> Element {
        rsx! {
            image::Root {
                image::Img { src: "   ".to_owned(), alt: "Missing".to_owned() }
                image::Fallback { "Unavailable" }
            }
        }
    }

    let html = render_with_effects(EmptyImgApp);
    assert!(!html.contains("<img"), "empty src must not render broken <img>: {html}");
    assert!(html.contains("data-status=\"error\""), "expected error status: {html}");
    assert!(html.contains("data-slot=\"image-fallback\""), "expected fallback slot: {html}");
}

#[test]
fn list_hides_empty_when_items_match_and_shows_when_none_match() {
    #[component]
    fn MatchingListApp() -> Element {
        rsx! {
            list::Root {
                default_query: "über".to_owned(),
                list::Content {
                    list::Section {
                        list::SectionHeader { "Group" }
                        list::Item { filter_text: Some("Überprüfung".to_owned()), "Item A" }
                    }
                    list::Empty { "No results" }
                }
            }
        }
    }

    let matching_html = render_with_effects(MatchingListApp);
    assert!(matching_html.contains("Item A"), "unicode match should render: {matching_html}");
    assert!(
        !matching_html.contains("data-slot=\"list-empty\""),
        "Empty must hide when items match: {matching_html}"
    );

    #[component]
    fn EmptyListApp() -> Element {
        rsx! {
            list::Root {
                default_query: "zzz".to_owned(),
                list::Content {
                    list::Section {
                        list::Item { filter_text: Some("Alpha".to_owned()), "Alpha" }
                    }
                    list::Empty { "No results" }
                }
            }
        }
    }

    let empty_html = render_with_effects(EmptyListApp);
    assert!(empty_html.contains("data-slot=\"list-empty\""), "Empty must show on 0 matches");
    assert!(!empty_html.contains("data-slot=\"list-item\""), "non-matching item must be hidden");
}

#[test]
fn carousel_indicators_emit_tablist_tab_and_aria_controls() {
    #[component]
    fn CarouselApp() -> Element {
        rsx! {
            carousel::Root {
                carousel::Viewport {
                    style: "max-width: 480px;",
                    carousel::Track {
                        carousel::Slide { index: 0, "One" }
                        carousel::Slide { index: 1, "Two" }
                    }
                }
                carousel::Indicators {
                    carousel::Indicator { index: 0 }
                    carousel::Indicator { index: 1 }
                }
            }
        }
    }

    let html = render_with_effects(CarouselApp);
    assert!(html.contains("role=\"tablist\""), "missing tablist: {html}");
    assert!(html.contains("role=\"tab\""), "missing tab: {html}");
    assert!(html.contains("aria-controls=\""), "missing aria-controls: {html}");
    assert!(
        html.contains("overflow: hidden;") && html.contains("max-width: 480px;"),
        "viewport style must merge caller style: {html}"
    );
}

#[test]
fn app_shell_and_topbar_share_drawer_state_and_stable_toggle_label() {
    #[component]
    fn ShellApp() -> Element {
        rsx! {
            app_shell::AppShell {
                mobile_menu_open: true,
                sidebar: rsx! { nav { "Sidebar" } },
                topbar: rsx! {
                    topbar_frame::TopbarFrame {
                        show_mobile_menu_button: true,
                        sidebar_collapsed: true,
                        on_toggle_sidebar: move |()| {},
                    }
                },
                "Body"
            }
        }
    }

    let html = render_with_effects(ShellApp);
    assert!(html.contains("role=\"dialog\""), "open mobile sidebar should be modal dialog");
    assert!(html.contains("aria-modal=\"true\""));
    assert!(html.contains("aria-label=\"Toggle sidebar\""), "toggle label must stay stable");
    assert!(html.contains("aria-expanded=\"false\""), "collapsed sidebar reports expanded=false");
    assert!(html.contains("aria-expanded=\"true\""), "mobile menu reflects open drawer context");
    assert!(!html.contains("aria-pressed="), "sidebar toggle should avoid aria-pressed conflict");
}

#[test]
fn grid_layout_handles_extreme_coords_without_overflow() {
    #[component]
    fn ExtremeGridApp() -> Element {
        rsx! {
            grid_layout::Root {
                columns: 12,
                grid_layout::Item {
                    rect: grid_layout::GridItemRect::new(usize::MAX, usize::MAX, 2, 1),
                    "Cell"
                }
            }
        }
    }

    let html = render_with_effects(ExtremeGridApp);
    assert!(html.contains("data-slot=\"grid-layout-item\""));
}
