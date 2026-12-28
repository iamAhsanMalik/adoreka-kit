//! Regression and SSR WAI-ARIA tests for Wave 3C content and selection primitives.

use adoreka_headless::choice_cards::{self, ChoiceCardOption};
use adoreka_headless::markdown::{self, MarkdownBlock, extract_toc, parse_markdown_blocks};
use adoreka_headless::radio_group;
use adoreka_headless::tag_input;
use adoreka_headless::text_view::{self, TextBlock};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn markdown_deduplicates_heading_slugs_and_avoids_numeric_collisions() {
    let source = "# Setup\n## Setup\n### Setup\n## Setup 2\n### Setup";
    let blocks = parse_markdown_blocks(source);
    let ids: Vec<&str> = blocks
        .iter()
        .filter_map(|b| match b {
            MarkdownBlock::Heading { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(ids, vec!["setup", "setup-2", "setup-3", "setup-2-2", "setup-4"]);
    let toc = extract_toc("# Setup 2\n## Setup\n### Setup");
    let toc_ids: Vec<&str> = toc.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(toc_ids, vec!["setup-2", "setup", "setup-3"]);
}

#[test]
fn markdown_renders_distinct_h1_through_h6_and_unique_ids() {
    #[component]
    fn App() -> Element {
        let src = "# Setup\n## Setup\n### Level 3\n#### Level 4\n##### Level 5\n###### Level 6";
        rsx! {
            markdown::Root { source: src.to_string() }
        }
    }

    let html = render_element(rsx! { App {} });
    assert!(html.contains(r#"<h1 id="setup">Setup</h1>"#), "missing h1 setup: {html}");
    assert!(html.contains(r#"<h2 id="setup-2">Setup</h2>"#), "missing h2 setup-2: {html}");
    assert!(html.contains(r#"<h3 id="level-3">Level 3</h3>"#), "missing h3: {html}");
    assert!(html.contains(r#"<h4 id="level-4">Level 4</h4>"#), "missing h4: {html}");
    assert!(html.contains(r#"<h5 id="level-5">Level 5</h5>"#), "missing h5: {html}");
    assert!(html.contains(r#"<h6 id="level-6">Level 6</h6>"#), "missing h6: {html}");
}

#[test]
fn text_view_renders_sanitized_markdown_and_keeps_legacy_parser() {
    let legacy = text_view::parse_markdown_blocks("# Hi\n## Sub\n> Quote\nBody");
    assert_eq!(
        legacy,
        vec![
            TextBlock::Heading(1, "Hi".to_string()),
            TextBlock::Heading(2, "Sub".to_string()),
            TextBlock::Quote("Quote".to_string()),
            TextBlock::Paragraph("Body".to_string()),
        ]
    );

    #[component]
    fn App() -> Element {
        let src = "# Overview\n#### Details\n- Item **one**\n- [Docs](https://example.com) and [Bad](javascript:alert(1))\n> Quote\n```rust\nlet x = 1;\n```";
        rsx! {
            text_view::Root {
                text_view::Content { source: src.to_string() }
            }
        }
    }

    let html = render_element(rsx! { App {} });
    assert!(html.contains(r#"data-slot="text-view""#), "missing text-view: {html}");
    assert!(html.contains(r#"data-slot="text-view-content""#), "missing text-view-content: {html}");
    assert!(html.contains(r#"data-slot="text-view-code""#), "missing text-view-code: {html}");
    assert!(html.contains(r#"<h1 id="overview">Overview</h1>"#), "missing h1: {html}");
    assert!(html.contains(r#"<h4 id="details">Details</h4>"#), "missing h4: {html}");
    assert!(html.contains("<ul>") && html.contains("<li>"), "missing list: {html}");
    assert!(html.contains("<strong>one</strong>"), "missing bold: {html}");
    assert!(html.contains(r#"href="https://example.com""#), "missing safe link: {html}");
    assert!(!html.contains("javascript:"), "unsafe link leaked: {html}");
    assert!(html.contains("Bad"), "sanitized link label missing: {html}");
    assert!(html.contains("<blockquote>"), "missing blockquote: {html}");
}

#[test]
fn choice_cards_keeps_tab_stop_when_selected_option_is_disabled() {
    #[component]
    fn App() -> Element {
        rsx! {
            choice_cards::ChoiceCards {
                value: "a".to_string(),
                options: vec![
                    ChoiceCardOption::new("a", "Legacy").disabled(true),
                    ChoiceCardOption::new("b", "Standard"),
                    ChoiceCardOption::new("c", "Enterprise"),
                ],
            }
        }
    }

    let html = render_element(rsx! { App {} });
    assert_eq!(html.matches(r#"tabindex="0""#).count(), 1, "expected one tab stop: {html}");
    assert_eq!(html.matches(r#"tabindex="-1""#).count(), 2, "expected two non-tab stops: {html}");
    assert!(
        html.contains(r#"aria-checked="true""#) && html.contains(r#"data-disabled="""#),
        "selected disabled option missing attrs: {html}"
    );
    let standard_btn =
        html.split("Standard").next().and_then(|s| s.rsplit("<button").next()).unwrap_or("");
    assert!(
        standard_btn.contains(r#"tabindex="0""#),
        "enabled fallback should hold tabindex=0: {html}"
    );
}

#[test]
fn radio_group_sets_checked_tab_stop_and_skips_disabled_checked_item() {
    #[component]
    fn CheckedEnabled() -> Element {
        rsx! {
            radio_group::Root {
                value: None,
                default_value: "b".to_string(),
                radio_group::Item { index: 0, value: "a".to_string(), "Alpha" }
                radio_group::Item { index: 1, value: "b".to_string(), "Beta" }
            }
        }
    }

    let html = render_element(rsx! { CheckedEnabled {} });
    let beta_segment = html.split("Beta").next().unwrap_or("");
    let beta_btn = beta_segment.rsplit("<button").next().unwrap_or("");
    assert!(
        beta_btn.contains(r#"aria-checked="true""#) && beta_btn.contains(r#"tabindex="0""#),
        "checked radio item should have tabindex=0: {html}"
    );

    #[component]
    fn CheckedDisabled() -> Element {
        rsx! {
            radio_group::Root {
                value: None,
                default_value: "a".to_string(),
                radio_group::Item { index: 0, value: "a".to_string(), disabled: true, "Alpha" }
                radio_group::Item { index: 1, value: "b".to_string(), "Beta" }
            }
        }
    }

    let html_disabled = render_element(rsx! { CheckedDisabled {} });
    let alpha_seg = html_disabled.split("Alpha").next().unwrap_or("");
    let alpha_btn = alpha_seg.rsplit("<button").next().unwrap_or("");
    assert!(
        alpha_btn.contains("disabled") && alpha_btn.contains(r#"aria-checked="true""#),
        "disabled checked radio item missing attrs: {html_disabled}"
    );
}

#[test]
fn tag_input_stays_readonly_at_limit_and_renders_live_region() {
    #[component]
    fn App() -> Element {
        rsx! {
            tag_input::TagInput {
                tags: vec!["rust".to_owned(), "wasm".to_owned()],
                max_tags: Some(2),
            }
        }
    }

    let html = render_element(rsx! { App {} });
    assert!(html.contains(r#"data-limit-reached="""#), "missing limit flag: {html}");
    assert!(html.contains("readonly"), "input must be readonly at limit: {html}");
    assert!(html.contains(r#"aria-readonly="true""#), "missing aria-readonly: {html}");

    let input_tag =
        html.split("<input").nth(1).and_then(|rest| rest.split('>').next()).unwrap_or("");
    assert!(
        !input_tag.contains("disabled"),
        "input must remain enabled for Backspace: {input_tag}"
    );

    assert!(html.contains(r#"role="status""#), "missing status live region: {html}");
    assert!(html.contains(r#"aria-live="polite""#), "missing aria-live polite: {html}");
    assert!(html.contains(r#"aria-atomic="true""#), "missing aria-atomic true: {html}");
}
