//! Security sanitization, safe parsing, and QR/barcode quiet-zone regression tests.

use adoreka_headless::markdown::{InlineSpan, is_safe_markdown_url, parse_inline_spans};
use adoreka_headless::primitives::pdf_viewer::sanitize_pdf_url;
use adoreka_headless::primitives::qr_code::{
    self, QrErrorCorrection, QrPayload, encode_code128_bars, encode_qr_matrix,
};
use adoreka_headless::primitives::user_menu::{UserMenu, UserProfileInfo};
use adoreka_headless::primitives::video_player::sanitize_media_url;
use adoreka_headless::primitives::{breadcrumb, image, pagination};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn blob_url_allowlist_accepts_only_safe_origins() {
    let rejected = [
        "blob:javascript:alert(1)",
        "BLOB:JAVASCRIPT:alert(1)",
        "blob:data:text/html,<script>alert(1)</script>",
        "blob:file:///etc/passwd",
        "blob:evil",
        "blob://example.com/uuid",
        "blob:null",
    ];
    for url in rejected {
        assert!(sanitize_pdf_url(url).is_none(), "pdf sanitizer accepted disallowed blob: {url:?}");
        assert!(
            sanitize_media_url(url).is_none(),
            "media sanitizer accepted disallowed blob: {url:?}"
        );
    }

    let accepted = [
        "blob:https://example.com/550e8400-e29b-41d4-a716-446655440000",
        "blob:http://localhost:8080/item-1",
        "blob:null/abc-123",
    ];
    for url in accepted {
        assert_eq!(sanitize_pdf_url(url).as_deref(), Some(url));
        assert_eq!(sanitize_media_url(url).as_deref(), Some(url));
    }
}

#[test]
fn markdown_url_and_inline_parser_block_bypasses_and_preserve_utf8() {
    let bad = [
        "/\\evil.com/path",
        "\\/evil.com/path",
        "\\\\evil.com/path",
        "//evil.com/path",
        "https://example.com/\x01bad",
        "https://example.com/\r\nbad",
        "https://example.com/\x7fbad",
        "javascript:alert(1)",
        "blob:https://example.com/uuid",
    ];
    for url in bad {
        assert!(!is_safe_markdown_url(url), "markdown accepted unsafe url: {url:?}");
    }

    assert!(is_safe_markdown_url("https://example.com/docs"));
    assert!(is_safe_markdown_url("http://example.com"));
    assert!(is_safe_markdown_url("mailto:hi@example.com"));
    assert!(is_safe_markdown_url("#section"));
    assert!(is_safe_markdown_url("/docs"));
    assert!(is_safe_markdown_url("./guide"));
    assert!(is_safe_markdown_url("../guide"));

    let spans =
        parse_inline_spans("Héllo `rsx!` **böld** [bad](/\\evil.com) [ok](https://example.com) 🎉");
    assert_eq!(
        spans,
        vec![
            InlineSpan::Text("Héllo ".to_string()),
            InlineSpan::Code("rsx!".to_string()),
            InlineSpan::Text(" ".to_string()),
            InlineSpan::Bold("böld".to_string()),
            InlineSpan::Text(" ".to_string()),
            InlineSpan::Text("bad ".to_string()),
            InlineSpan::Link { label: "ok".to_string(), url: "https://example.com".to_string() },
            InlineSpan::Text(" 🎉".to_string()),
        ]
    );
}

#[test]
fn user_menu_sanitizes_avatar_and_marks_image_decorative() {
    let unsafe_html = dioxus_ssr::render_element(rsx! {
        UserMenu {
            profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com")
                .avatar_url("javascript:alert(1)"),
        }
    });
    assert!(!unsafe_html.contains("javascript:"));
    assert!(!unsafe_html.contains("data-slot=\"user-menu-avatar\""));
    assert!(unsafe_html.contains("data-slot=\"user-menu-initials\""));
    assert!(unsafe_html.contains("AL"));

    let blob_bad = dioxus_ssr::render_element(rsx! {
        UserMenu {
            profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com")
                .avatar_url("blob:javascript:alert(1)"),
        }
    });
    assert!(!blob_bad.contains("blob:javascript:"));
    assert!(blob_bad.contains("data-slot=\"user-menu-initials\""));

    let valid_html = dioxus_ssr::render_element(rsx! {
        UserMenu {
            profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com")
                .avatar_url("https://example.com/ada.png"),
        }
    });
    assert!(valid_html.contains("src=\"https://example.com/ada.png\""));
    assert!(valid_html.contains("alt=\"\""));
    assert!(!valid_html.contains("data-slot=\"user-menu-initials\""));
}

#[test]
fn breadcrumb_and_pagination_strip_unsafe_hrefs() {
    let crumb_html = dioxus_ssr::render_element(rsx! {
        breadcrumb::Root {
            breadcrumb::List {
                breadcrumb::Item {
                    breadcrumb::Link { href: "javascript:alert(1)".to_string(), "Bad" }
                }
                breadcrumb::Item {
                    breadcrumb::Link { href: "/\\evil.com".to_string(), "Slash" }
                }
                breadcrumb::Item {
                    breadcrumb::Link { href: "/docs".to_string(), "Docs" }
                }
            }
        }
    });
    assert!(!crumb_html.contains("javascript:"));
    assert!(!crumb_html.contains("evil.com"));
    assert_eq!(crumb_html.matches("href=").count(), 1);
    assert!(crumb_html.contains("href=\"/docs\""));

    let page_html = render(|| {
        rsx! {
            pagination::Root {
                pagination::Content {
                    pagination::Item {
                        pagination::Link { href: "javascript:alert(1)".to_string(), "Bad" }
                    }
                    pagination::Item {
                        pagination::Link { href: "/\\evil.com".to_string(), "Slash" }
                    }
                    pagination::Item {
                        pagination::Link { href: "/page/1".to_string(), disabled: true, "1" }
                    }
                    pagination::Item {
                        pagination::Link { href: "/page/2".to_string(), active: true, "2" }
                    }
                }
            }
        }
    });
    assert!(!page_html.contains("javascript:"));
    assert!(!page_html.contains("evil.com"));
    assert!(!page_html.contains("href=\"/page/1\""));
    assert_eq!(page_html.matches("href=").count(), 1);
    assert!(page_html.contains("href=\"/page/2\""));
}

#[test]
fn image_omits_unsafe_src_and_transitions_to_error_in_effect() {
    #[component]
    fn BadImageApp() -> Element {
        rsx! {
            image::Root {
                image::Img { src: "javascript:alert(1)".to_string(), alt: "Unsafe" }
                image::Fallback { "Broken" }
            }
        }
    }

    let mut dom = VirtualDom::new(BadImageApp);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    let html = dioxus_ssr::render(&dom);
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("src="));
    assert!(html.contains("data-status=\"error\""));
    assert!(html.contains("data-slot=\"image-fallback\""));

    let valid_html = render(|| {
        rsx! {
            image::Root {
                image::Img {
                    src: "blob:https://example.com/12345".to_string(),
                    alt: "Avatar",
                }
            }
        }
    });
    assert!(valid_html.contains("src=\"blob:https://example.com/12345\""));
}

#[test]
fn qr_payload_formatters_escape_delimiter_and_query_injection() {
    let raw_key = ["a\\b", ":c,", "\"d"].concat();
    let wifi = QrPayload::wifi("Cafe;S:Fake\r\n", &raw_key, "WPA;T:nopass");
    assert_eq!(wifi, "WIFI:T:WPA\\;T\\:nopass;S:Cafe\\;S\\:Fake;P:a\\\\b\\:c\\,\\\"d;;");
    assert!(!wifi.contains('\r') && !wifi.contains('\n'));

    let vcard = QrPayload::vcard("Doe;John,Jr\r\nTEL:999", "+1,2;3\\4\n", "a@b.com\rEND:VCARD");
    assert_eq!(
        vcard,
        "BEGIN:VCARD\nVERSION:3.0\nFN:Doe\\;John\\,Jr\\nTEL:999\nTEL:+1\\,2\\;3\\\\4\\n\nEMAIL:a@b.com\\nEND:VCARD\nEND:VCARD"
    );

    let mail = QrPayload::mailto("user@example.com\r\n?bcc=x", "Hi & Bye\r\n=1");
    assert_eq!(mail, "mailto:user@example.com%3Fbcc%3Dx?subject=Hi%20%26%20Bye%3D1");

    let otp = QrPayload::totp("My:Org/Team\r\n", "a:b?c&d", "jbsw y3dp&x=1==");
    assert_eq!(
        otp,
        "otpauth://totp/My%3AOrg%2FTeam:a%3Ab%3Fc%26d?secret=JBSWY3DPX==&issuer=My%3AOrg%2FTeam"
    );
}

#[test]
fn qr_frame_and_barcode_components_include_iso_quiet_zones() {
    let payload = "ADOREKA-QR";
    let matrix = encode_qr_matrix(payload.as_bytes(), QrErrorCorrection::Medium).unwrap();
    let expected_qr_box = format!("viewBox=\"0 0 {} {}\"", matrix.size + 8, matrix.size + 8);
    let (bar_w, _) = encode_code128_bars("ABC").unwrap();
    let expected_bar_box = format!("viewBox=\"0 0 {} 32\"", bar_w + 20);

    #[component]
    fn CodesApp() -> Element {
        rsx! {
            qr_code::Root { value: "ADOREKA-QR".to_string(),
                qr_code::Frame {}
            }
            qr_code::Barcode { value: "ABC".to_string() }
        }
    }

    let html = render(CodesApp);
    assert!(html.contains(&expected_qr_box), "missing QR quiet zone box: {expected_qr_box}");
    assert!(
        html.contains("<path d=\"M4 4"),
        "expected QR path starting at quiet zone (4,4): {html}"
    );
    assert!(html.contains(&expected_bar_box), "missing barcode quiet zone box: {expected_bar_box}");
    assert!(html.contains("x=\"10\""));
}
