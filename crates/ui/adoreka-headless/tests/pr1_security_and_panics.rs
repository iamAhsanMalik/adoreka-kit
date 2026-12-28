//! Regression tests for PR 1 security (XSS/URL/SVG) and panic/overflow hotfixes.

use adoreka_headless::primitives::media_lightbox::{LightboxItem, MediaLightbox};
use adoreka_headless::primitives::pdf_viewer::sanitize_pdf_url;
use adoreka_headless::primitives::qr_code::{
    QrErrorCorrection, encode_qr_matrix, render_code128_svg,
};
use adoreka_headless::primitives::resizable;
use adoreka_headless::primitives::table_pagination::pagination_bounds;
use adoreka_headless::primitives::video_player::sanitize_media_url;
use dioxus::prelude::*;

#[test]
fn url_sanitizers_reject_xss_and_protocol_relative_vectors() {
    let bad_urls = [
        "",
        "   ",
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "  \tjava\nscript:alert(1)",
        "\x01javascript:alert(1)",
        "vbscript:msgbox(1)",
        "data:text/html,<script>alert(1)</script>",
        "//evil.com/payload.pdf",
        "/\\evil.com/payload.pdf",
        "\\/evil.com/payload.pdf",
        "\\\\evil.com/payload.pdf",
        "file:///etc/passwd",
    ];
    for url in bad_urls {
        assert!(sanitize_pdf_url(url).is_none(), "pdf sanitizer accepted unsafe url: {url:?}");
        assert!(sanitize_media_url(url).is_none(), "media sanitizer accepted unsafe url: {url:?}");
    }

    let good_urls = [
        "https://example.com/a.pdf",
        "http://example.com/a.mp4",
        "blob:https://app.example/123",
        "/assets/doc.pdf",
        "./doc.pdf",
        "../doc.pdf",
    ];
    for url in good_urls {
        assert_eq!(sanitize_pdf_url(url).as_deref(), Some(url));
        assert_eq!(sanitize_media_url(url).as_deref(), Some(url));
    }
}

#[test]
fn media_lightbox_strips_unsafe_download_and_stage_urls() {
    let html = dioxus_ssr::render_element(rsx! {
        MediaLightbox {
            open: true,
            items: vec![
                LightboxItem::pdf("javascript:alert(1)")
                    .title("Bad PDF")
                    .download_href("//evil.com/dl.pdf"),
            ],
        }
    });
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("//evil.com"));
    assert!(!html.contains("data-slot=\"media-lightbox-download\""));
    assert!(!html.contains("data-slot=\"media-lightbox-pdf-link\""));

    let html_img = dioxus_ssr::render_element(rsx! {
        MediaLightbox {
            open: true,
            items: vec![
                LightboxItem::image("javascript:alert(1)")
                    .title("Bad Img")
                    .download_href("https://example.com/ok.png"),
            ],
        }
    });
    assert!(!html_img.contains("javascript:"));
    assert!(!html_img.contains("data-slot=\"media-lightbox-image\""));
    assert!(html_img.contains("https://example.com/ok.png"));
}

#[test]
fn qr_and_barcode_svg_escape_xml_attribute_injection() {
    let fg = "\" onload=\"alert(1)";
    let bg = "'><script>alert(1)</script>";

    let qr_svg =
        encode_qr_matrix(b"https://adoreka.dev", QrErrorCorrection::Medium).unwrap().to_svg(fg, bg);
    assert!(!qr_svg.contains("onload=\"alert(1)"));
    assert!(!qr_svg.contains("<script>"));
    assert!(qr_svg.contains("&quot;"));
    assert!(qr_svg.contains("&lt;script&gt;"));

    let bar_svg = render_code128_svg("ADOREKA-123", 48, fg, bg).unwrap();
    assert!(!bar_svg.contains("onload=\"alert(1)"));
    assert!(!bar_svg.contains("<script>"));
    assert!(bar_svg.contains("&quot;"));
    assert!(bar_svg.contains("&#39;"));
}

#[test]
fn resizable_handles_nan_infinity_and_inverted_bounds_without_panic() {
    let html_nan = dioxus_ssr::render_element(rsx! {
        resizable::Group {
            default_size: f64::NAN,
            min_size: f64::NAN,
            max_size: f64::NAN,
            resizable::Panel { primary: true, "A" }
            resizable::Handle { step: f64::NAN }
            resizable::Panel { primary: false, "B" }
        }
    });
    assert!(html_nan.contains("role=\"separator\""));
    assert!(!html_nan.contains("NaN"));

    let html_inv = dioxus_ssr::render_element(rsx! {
        resizable::Group {
            default_size: 50.0,
            min_size: 80.0,
            max_size: 20.0,
            resizable::Panel { primary: true, "A" }
            resizable::Handle {}
            resizable::Panel { primary: false, "B" }
        }
    });
    assert!(html_inv.contains("aria-valuemin=\"80\""));
    assert!(html_inv.contains("aria-valuemax=\"80\""));

    let html_inf = dioxus_ssr::render_element(rsx! {
        resizable::Group {
            default_size: f64::INFINITY,
            min_size: f64::NEG_INFINITY,
            max_size: f64::INFINITY,
            resizable::Panel { primary: true, "A" }
            resizable::Handle {}
            resizable::Panel { primary: false, "B" }
        }
    });
    assert!(html_inf.contains("role=\"separator\""));
}

#[test]
fn table_pagination_bounds_never_overflow() {
    assert_eq!(pagination_bounds(1, 10, 0), (1, 0, 0));
    assert_eq!(pagination_bounds(2, 10, 25), (3, 11, 20));
    assert_eq!(pagination_bounds(9, 10, 25), (3, 21, 25));
    assert_eq!(pagination_bounds(1, usize::MAX, usize::MAX), (1, 1, usize::MAX));
    assert_eq!(pagination_bounds(usize::MAX, usize::MAX, usize::MAX), (1, 1, usize::MAX));
    assert_eq!(pagination_bounds(usize::MAX, 1, usize::MAX), (usize::MAX, usize::MAX, usize::MAX));
    assert_eq!(
        pagination_bounds(usize::MAX, 2, usize::MAX),
        (usize::MAX.div_ceil(2), usize::MAX, usize::MAX)
    );
}
