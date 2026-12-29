//! Regression tests for PR #61 Group A custom form, input, command, and pagination fixes.

use adoreka_headless::command_palette::{CommandItem, CommandPaletteFrame, filter_command_items};
use adoreka_headless::pagination::{self, PaginationToken, pagination_pages};
use adoreka_headless::password_input::{PasswordInput, evaluate_password_strength};
use adoreka_headless::{command, form_field, meter, number_field, rating, search_field};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_ticks(app: fn() -> Element, ticks: usize) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn command_combobox_keeps_virtual_focus_and_option_tabindex() {
    #[component]
    fn App() -> Element {
        rsx! {
            command::Root {
                command::Input {}
                command::List {
                    command::Item { index: 0, value: "open", "Open" }
                    command::Item { index: 1, value: "save", "Save" }
                }
            }
        }
    }
    let html = render_with_ticks(App, 2);
    assert!(html.contains(r#"aria-autocomplete="list""#), "missing aria-autocomplete: {html}");
    assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "options need tabindex=-1: {html}");
    let src = include_str!("../src/primitives/command/mod.rs");
    assert!(
        !src.contains("roving.focus_move")
            && !src.contains("roving.focus_first")
            && !src.contains("roving.focus_last"),
        "command input must use virtual roving focus instead of stealing DOM focus"
    );
}

#[test]
fn command_palette_guards_empty_aria_merges_attrs_and_supports_unicode_filter() {
    #[component]
    fn EmptyPalette() -> Element {
        rsx! {
            CommandPaletteFrame {
                open: true,
                id: "my-palette",
                class: "palette-extra",
                items: vec![],
            }
        }
    }
    let empty_html = render_with_ticks(EmptyPalette, 2);
    assert!(empty_html.contains(r#"id="my-palette""#), "caller id lost: {empty_html}");
    assert!(empty_html.contains("palette-extra"), "caller class lost: {empty_html}");
    assert!(empty_html.contains(r#"tabindex="-1""#), "dialog needs tabindex=-1: {empty_html}");
    assert!(empty_html.contains(r#"aria-expanded="false""#), "empty must collapse: {empty_html}");
    assert!(!empty_html.contains("aria-controls="), "empty must omit aria-controls: {empty_html}");

    #[component]
    fn PopulatedPalette() -> Element {
        rsx! {
            CommandPaletteFrame {
                open: true,
                items: vec![CommandItem::new("cafe", "CAFÉ Menu", "Dining")],
            }
        }
    }
    let pop_html = render_with_ticks(PopulatedPalette, 2);
    assert!(pop_html.contains(r#"aria-expanded="true""#), "expected expanded: {pop_html}");
    assert!(pop_html.contains("aria-controls="), "expected aria-controls: {pop_html}");
    assert!(
        pop_html.matches(r#"tabindex="-1""#).count() >= 2,
        "dialog and option both need tabindex=-1: {pop_html}"
    );
    let unicode_hits = filter_command_items(&[CommandItem::new("c", "CAFÉ Menu", "Food")], "café");
    assert_eq!(unicode_hits.len(), 1, "unicode case-insensitive filter failed");
}

#[test]
fn escape_fallbacks_are_gated_to_non_wasm() {
    let confirm_src = include_str!("../src/primitives/confirm_dialog.rs");
    assert!(
        confirm_src.contains(r#"#[cfg(not(target_arch = "wasm32"))]"#),
        "confirm_dialog escape fallback must be non-wasm gated"
    );
    let palette_src = include_str!("../src/primitives/command_palette.rs");
    assert!(
        palette_src.contains(r#"#[cfg(not(target_arch = "wasm32"))]"#),
        "command_palette escape fallback must be non-wasm gated"
    );
    let search_src = include_str!("../src/primitives/search_field/components.rs");
    assert!(
        search_src.contains(r#"#[cfg(not(target_arch = "wasm32"))]"#),
        "search_field escape fallback must be non-wasm gated"
    );
}

#[test]
fn form_field_omits_aria_from_wrapper_div_and_keeps_hint_with_error() {
    #[component]
    fn App() -> Element {
        rsx! {
            form_field::FormField {
                for_id: "email-in",
                label: "Email",
                hint: "We will never share it",
                error: "Invalid email",
                input { id: "email-in" }
            }
        }
    }
    let html = render_with_ticks(App, 1);
    assert!(html.contains(r#"data-slot="form-field-hint""#), "hint dropped with error: {html}");
    assert!(html.contains(r#"data-slot="form-field-error""#), "missing error: {html}");
    let control_marker = html.find(r#"data-slot="form-field-control""#).unwrap_or(0);
    let control_end = html[control_marker..].find('>').map_or(html.len(), |i| control_marker + i);
    let control_slice = &html[control_marker..control_end];
    assert!(!control_slice.contains("aria-invalid"), "invalid attr on div wrapper: {html}");
    assert!(!control_slice.contains("aria-describedby"), "describedby on div wrapper: {html}");
}

#[test]
fn meter_handles_extreme_bounds_and_nan_without_overflow() {
    #[component]
    fn ExtremeMeter() -> Element {
        rsx! {
            meter::Root {
                value: 0.0,
                min: -1e308,
                max: 1e308,
                meter::Value {}
                meter::Track { meter::Indicator {} }
            }
        }
    }
    let html = render_with_ticks(ExtremeMeter, 2);
    assert!(!html.contains("NaN") && !html.contains("inf"), "overflowed meter: {html}");
    assert!(html.contains("50%"), "expected half-scaled 50%: {html}");
    assert!(html.contains("width: 50.00%;"), "expected 50.00% bar: {html}");

    #[component]
    fn NanMeter() -> Element {
        rsx! {
            meter::Root {
                value: f64::NAN,
                min: 10.0,
                max: 50.0,
                meter::Value {}
            }
        }
    }
    let nan_html = render_with_ticks(NanMeter, 2);
    assert!(!nan_html.contains("NaN"), "NaN leaked: {nan_html}");
    assert!(nan_html.contains(r#"aria-valuenow="10""#), "expected clamp to min: {nan_html}");
}

#[test]
fn number_field_sanitizes_controlled_values_and_sets_stepper_tabindex() {
    #[component]
    fn App() -> Element {
        rsx! {
            number_field::Root {
                value: Some(f64::NAN),
                min: 5.0,
                max: 25.0,
                number_field::Group {
                    number_field::Decrement { "-" }
                    number_field::Input { aria_label: Some("Qty".to_owned()) }
                    number_field::Increment { "+" }
                }
            }
        }
    }
    let html = render_with_ticks(App, 2);
    assert!(!html.contains("NaN"), "controlled NaN leaked: {html}");
    assert!(html.contains(r#"value="5""#), "expected clamped min 5: {html}");
    assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "steppers need tabindex=-1: {html}");
}

#[test]
fn rating_sanitizes_nan_and_exposes_half_star_aria() {
    #[component]
    fn NanRating() -> Element {
        rsx! {
            rating::Root {
                value: Some(f64::NAN),
                max: 5,
                for i in 1..=5 { rating::Item { value: i, "*" } }
            }
        }
    }
    let nan_html = render_with_ticks(NanRating, 2);
    assert!(!nan_html.contains("NaN"), "rating NaN leaked: {nan_html}");
    assert!(nan_html.contains(r#"aria-checked="false""#), "expected unchecked at 0: {nan_html}");

    #[component]
    fn HalfRating() -> Element {
        rsx! {
            rating::Root {
                default_value: 2.5,
                allow_half: true,
                max: 5,
                for i in 1..=5 { rating::Item { value: i, "*" } }
            }
        }
    }
    let half_html = render_with_ticks(HalfRating, 2);
    assert!(half_html.contains(r#"data-half="""#), "missing data-half: {half_html}");
    assert_eq!(
        half_html.matches(r#"aria-checked="true""#).count(),
        1,
        "expected exactly 1 checked radio at half step: {half_html}"
    );
    assert!(
        half_html.contains(r#"aria-label="2.5 out of 5""#),
        "missing descriptive half aria-label: {half_html}"
    );
}

#[test]
fn search_field_omits_controls_without_dropdown_and_sets_option_tabindex() {
    #[component]
    fn NoDropdown() -> Element {
        rsx! {
            search_field::Root {
                search_field::Control { search_field::Input {} }
            }
        }
    }
    let no_dd = render_with_ticks(NoDropdown, 2);
    assert!(!no_dd.contains("aria-controls="), "dangling aria-controls: {no_dd}");

    #[component]
    fn WithDropdown() -> Element {
        rsx! {
            search_field::Root {
                search_field::Control { search_field::Input {} }
                search_field::Dropdown {
                    search_field::Option { value: "a".to_string(), "Alpha" }
                }
            }
        }
    }
    let with_dd = render_with_ticks(WithDropdown, 2);
    assert!(with_dd.contains(r#"tabindex="-1""#), "option needs tabindex=-1: {with_dd}");
}

#[test]
fn password_strength_scores_non_empty_at_least_weak() {
    assert_eq!(evaluate_password_strength(""), 0);
    assert_eq!(evaluate_password_strength("a"), 1);
    assert_eq!(evaluate_password_strength("abc"), 1);
    assert_eq!(evaluate_password_strength("Abcdefgh"), 2);
    assert_eq!(evaluate_password_strength("Abcdefg1"), 3);
    assert_eq!(evaluate_password_strength("Abcdef1!"), 4);

    #[component]
    fn App() -> Element {
        rsx! { PasswordInput { value: "abc".to_owned(), show_strength: true } }
    }
    let html = render_with_ticks(App, 1);
    assert!(html.contains(r#"aria-valuenow="1""#), "expected score 1 for 'abc': {html}");
    assert!(html.contains("Weak"), "expected Weak label: {html}");
    assert!(!html.contains("Empty"), "non-empty must not say Empty: {html}");
    assert!(html.contains(r#"aria-label="Show password""#), "stable label required: {html}");
    assert!(html.contains(">Show</button>"), "visible Show required: {html}");
}

#[test]
fn pagination_fixes_single_page_ellipsis_disabled_link_role_and_context() {
    assert_eq!(
        pagination_pages(4, 10, 1),
        vec![
            PaginationToken::Page(1),
            PaginationToken::Page(2),
            PaginationToken::Page(3),
            PaginationToken::Page(4),
            PaginationToken::Page(5),
            PaginationToken::Ellipsis,
            PaginationToken::Page(10),
        ]
    );
    assert_eq!(
        pagination_pages(7, 10, 1),
        vec![
            PaginationToken::Page(1),
            PaginationToken::Ellipsis,
            PaginationToken::Page(6),
            PaginationToken::Page(7),
            PaginationToken::Page(8),
            PaginationToken::Page(9),
            PaginationToken::Page(10),
        ]
    );

    #[component]
    fn App() -> Element {
        rsx! {
            pagination::Root {
                page: Some(1usize),
                total_pages: Some(5usize),
                pagination::Content {
                    pagination::Item { pagination::Previous { "Back" } }
                    pagination::Item { pagination::Link { href: "/p/1".to_owned(), disabled: true, "1" } }
                    pagination::Item { pagination::Link { page: Some(1usize), "1" } }
                    pagination::Item { pagination::Next {} }
                }
            }
        }
    }
    let html = render_with_ticks(App, 2);
    assert!(html.contains(r#"role="link""#), "disabled stripped anchor needs role=link: {html}");
    assert!(html.contains(r#"aria-disabled="true""#), "missing aria-disabled: {html}");
    assert!(
        !html.contains(r#"aria-label="Go to previous page""#),
        "custom children should not get overridden by hardcoded aria-label: {html}"
    );
    assert!(
        html.contains(r#"aria-label="Go to next page""#),
        "default Next button should keep aria-label: {html}"
    );
    assert!(html.contains(r#"aria-current="page""#), "context-wired active link missing: {html}");
}
