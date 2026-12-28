//! Unit and SSR tests for PR #61 Group 61C content, display, QR, and Markdown fixes.

use adoreka_headless::markdown::{self, InlineSpan, MarkdownBlock, parse_inline_spans};
use adoreka_headless::primitives::qr_code::{self, QrErrorCorrection, QrShape, render_code128_svg};
use adoreka_headless::primitives::{
    carousel, code_block, copy_button, image, list, stat_card, stepper, table_pagination, text_view,
};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn qr_frame_renders_single_path_and_non_empty_alerts() {
    #[component]
    fn SquareQr() -> Element {
        rsx! {
            qr_code::Root {
                value: "https://adoreka.dev".to_owned(),
                shape: QrShape::Square,
                qr_code::Frame {}
            }
        }
    }
    let html = render_with_effects(SquareQr);
    assert_eq!(html.matches("<path").count(), 1, "expected single <path>: {html}");
    assert!(!html.contains("<rect"), "Frame SVG must not emit <rect> nodes: {html}");
    assert!(html.contains("M4 4h7v1h-7z"), "expected merged finder top span at quiet zone: {html}");

    #[component]
    fn RoundedQr() -> Element {
        rsx! {
            qr_code::Root {
                value: "hello".to_owned(),
                shape: QrShape::Rounded,
                qr_code::Frame {}
            }
        }
    }
    let rounded_html = render_with_effects(RoundedQr);
    assert_eq!(rounded_html.matches("<path").count(), 1);
    assert!(!rounded_html.contains("<rect"));

    #[component]
    fn DotsQr() -> Element {
        rsx! {
            qr_code::Root {
                value: "hello".to_owned(),
                shape: QrShape::Dots,
                qr_code::Frame {}
            }
        }
    }
    let dots_html = render_with_effects(DotsQr);
    assert_eq!(dots_html.matches("<path").count(), 1);
    assert!(dots_html.contains("a.5 .5 0 1 0 0 1"), "expected dot circle arcs: {dots_html}");

    #[component]
    fn OversizedQr() -> Element {
        rsx! {
            qr_code::Root {
                value: "X".repeat(2954),
                level: QrErrorCorrection::Low,
                qr_code::Frame {}
            }
        }
    }
    let err_html = render_with_effects(OversizedQr);
    assert!(err_html.contains("role=\"alert\""));
    assert!(err_html.contains("QR code payload exceeds maximum capacity"));

    #[component]
    fn BadBarcode() -> Element {
        rsx! { qr_code::Barcode { value: "aéb".to_owned() } }
    }
    let bar_err = render_with_effects(BadBarcode);
    assert!(bar_err.contains("role=\"alert\""));
    assert!(bar_err.contains("Barcode contains unsupported characters"));

    let zero_h = render_code128_svg("ABC", 0, "#000", "#fff");
    assert!(
        zero_h.as_ref().is_ok_and(|s| s.contains("viewBox=\"0 0 ") && s.contains("height=\"1\""))
    );
}

#[test]
fn markdown_and_text_view_punctuation_slugs_inline_headings_parens_and_tabindex() {
    let blocks = markdown::parse_markdown_blocks("# !!!\n## ???\n### Section");
    let ids: Vec<&str> = blocks
        .iter()
        .filter_map(|b| match b {
            MarkdownBlock::Heading { id, .. } => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(ids, vec!["section", "section-2", "section-3"]);

    let spans = parse_inline_spans(
        "[not closed [Rust](https://en.wikipedia.org/wiki/Rust_(programming_language)) end",
    );
    assert_eq!(
        spans,
        vec![
            InlineSpan::Text("[not closed ".to_owned()),
            InlineSpan::Link {
                label: "Rust".to_owned(),
                url: "https://en.wikipedia.org/wiki/Rust_(programming_language)".to_owned(),
            },
            InlineSpan::Text(" end".to_owned()),
        ]
    );

    #[component]
    fn MdApp() -> Element {
        rsx! {
            markdown::Root { source: "# !!!\n## **Bold** Heading\n```rs\nfn a() {}\n```".to_owned() }
            text_view::Root {
                text_view::Content { source: "# `Code` Title\n```rs\nlet x = 1;\n```".to_owned() }
                text_view::CodeBlock { "let y = 2;" }
            }
        }
    }
    let html = render_with_effects(MdApp);
    assert!(html.contains(r#"id="section""#), "missing fallback slug: {html}");
    assert!(html.contains("<strong>Bold</strong> Heading"), "missing inline bold heading: {html}");
    assert!(html.contains("<code>Code</code> Title"), "missing inline code heading: {html}");
    assert_eq!(
        html.matches("tabindex=\"0\"").count(),
        3,
        "all <pre> blocks need tabindex=0: {html}"
    );
}

#[test]
fn stat_card_handles_extreme_ranges_tiny_scientific_and_short_heights() {
    let extreme = stat_card::sparkline_polyline_points(&[-1e308, 0.0, 1e308], 100.0, 28.0);
    assert!(!extreme.contains("NaN") && !extreme.contains("inf"));
    assert_eq!(extreme, "0.0,26.0 50.0,14.0 100.0,2.0");

    let tiny = stat_card::sparkline_polyline_points(&[1e-12, 2e-12, 3e-12], 100.0, 28.0);
    assert_eq!(tiny, "0.0,26.0 50.0,14.0 100.0,2.0");

    let flat = stat_card::sparkline_polyline_points(&[5.0, 5.0, 5.0], 100.0, 28.0);
    assert_eq!(flat, "0.0,14.0 50.0,14.0 100.0,14.0");

    let short = stat_card::sparkline_polyline_points(&[0.0, 1.0], 10.0, 2.0);
    assert_eq!(short, "0.0,2.0 10.0,0.0");
    assert!(!short.contains('-'), "short sparkline must not emit negative Y: {short}");
}

#[test]
fn table_pagination_deduplicates_options_and_never_injects_zero() {
    #[component]
    fn PagApp() -> Element {
        rsx! {
            table_pagination::TablePaginationBar {
                page: 1,
                page_size: 0,
                total_items: 40,
                page_size_options: vec![0, 10, 25, 10, 50, 25],
            }
        }
    }
    let html = render_with_effects(PagApp);
    assert!(!html.contains(r#"<option value="0""#), "must never render 0 option: {html}");
    assert!(!html.contains(r#"value="0""#), "select must not expose 0 value: {html}");
    assert_eq!(html.matches("<option ").count(), 3, "options must be deduplicated: {html}");
}

#[test]
fn carousel_uses_tabpanel_tablist_label_and_disables_bounds() {
    #[component]
    fn CarApp() -> Element {
        rsx! {
            carousel::Root {
                loop_slides: false,
                default_index: 0,
                carousel::Previous { "Prev" }
                carousel::Next { "Next" }
                carousel::Viewport {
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
    let html = render_with_effects(CarApp);
    assert!(html.contains(r#"role="tabpanel""#), "slide must use tabpanel role: {html}");
    assert!(
        html.contains(r#"aria-label="Slide indicators""#),
        "tablist must expose Slide indicators label: {html}"
    );
    assert!(
        html.contains("disabled") && html.contains("data-slot=\"carousel-prev\""),
        "Previous must be disabled at index 0 when !loop_slides: {html}"
    );
}

#[test]
fn copy_button_code_block_image_list_and_stepper_a11y() {
    #[component]
    fn CopyAndCodeApp() -> Element {
        rsx! {
            copy_button::CopyButton { text: "abc".to_owned() }
            code_block::CodeBlock { code: "let a = 1;".to_owned() }
            image::Root {
                image::Img { id: "hero-img", src: "https://example.com/a.png", alt: "Hero" }
            }
            list::Root {
                list::Content {
                    list::Item { filter_text: Some("one".to_owned()), "One" }
                }
            }
            list::Root {
                list::Content {
                    list::Section {
                        list::SectionHeader { "Group" }
                        list::Item { filter_text: Some("a".to_owned()), "A" }
                    }
                    list::Empty { "None" }
                }
            }
            stepper::Root {
                default_step: 0,
                stepper::Item {
                    step: 0,
                    stepper::Trigger { "First" }
                }
                stepper::Item {
                    step: 1,
                    disabled: true,
                    stepper::Trigger { "Second" }
                }
            }
        }
    }
    let html = render_with_effects(CopyAndCodeApp);
    assert!(
        html.contains(r#"role="status" aria-live="polite""#),
        "expected live status sibling: {html}"
    );
    assert!(!html.contains(r#"data-slot="copy-button" aria-label="Copy" aria-live"#));
    assert!(html.contains(r#"aria-label="Code block""#), "pre must have aria-label: {html}");
    assert!(!html.contains("data-language="), "None language must omit data-language: {html}");
    assert!(html.contains(r#"id="hero-img""#), "explicit image id must be preserved: {html}");
    assert!(html.contains(r#"role="list""#), "flat list content should have role=list: {html}");
    assert!(
        html.contains(r#"role="listitem""#),
        "flat list item should have role=listitem: {html}"
    );
    assert!(
        html.contains(r#"aria-current="step""#) && html.contains(r#"data-slot="stepper-trigger""#),
        "active stepper trigger must emit aria-current=step: {html}"
    );
    assert!(
        html.contains(r#"data-disabled=""#),
        "disabled stepper item/trigger must emit data-disabled: {html}"
    );
}

#[test]
fn sectioned_list_links_header_and_hides_empty_on_match() {
    #[component]
    fn SectionedListApp() -> Element {
        rsx! {
            list::Root {
                list::Content {
                    list::Section {
                        list::SectionHeader { "Group" }
                        list::Item { filter_text: Some("a".to_owned()), "A" }
                    }
                    list::Empty { "None" }
                }
            }
        }
    }
    let sec_html = render_with_effects(SectionedListApp);
    assert!(sec_html.contains("aria-labelledby=\""), "section should link to header: {sec_html}");
    assert!(
        !sec_html.contains(r#"data-slot="list-empty""#),
        "empty should hide on match: {sec_html}"
    );
}
