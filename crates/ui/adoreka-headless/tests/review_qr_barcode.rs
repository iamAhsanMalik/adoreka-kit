//! Regression tests for ISO/IEC 18004 QR Code Versions 1–40 and Code 128B validation.

use adoreka_headless::primitives::qr_code::{
    self, BarcodeEncodeError, QrEncodeError, QrErrorCorrection, encode_code128_bars,
    encode_qr_matrix, render_code128_svg,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn qr_versions_11_through_40_encode_without_truncation() {
    let p300 = vec![b'A'; 300];
    let m300 = encode_qr_matrix(&p300, QrErrorCorrection::Low).unwrap();
    assert!(m300.size >= 17 + 4 * 11, "expected V11+, got size {}", m300.size);
    assert_eq!((m300.size - 17) % 4, 0);

    let p1000 = vec![b'B'; 1000];
    let m1000 = encode_qr_matrix(&p1000, QrErrorCorrection::Low).unwrap();
    assert!(m1000.size >= 17 + 4 * 22, "expected V22+, got size {}", m1000.size);
    assert_eq!((m1000.size - 17) % 4, 0);

    let p2953 = vec![b'Z'; 2953];
    let m40 = encode_qr_matrix(&p2953, QrErrorCorrection::Low).unwrap();
    assert_eq!(m40.size, 177);

    let m40_m = encode_qr_matrix(&vec![b'M'; 2331], QrErrorCorrection::Medium).unwrap();
    assert_eq!(m40_m.size, 177);

    let m40_q = encode_qr_matrix(&vec![b'Q'; 1663], QrErrorCorrection::Quartile).unwrap();
    assert_eq!(m40_q.size, 177);

    let m40_h = encode_qr_matrix(&vec![b'H'; 1273], QrErrorCorrection::High).unwrap();
    assert_eq!(m40_h.size, 177);
}

#[test]
fn qr_payload_above_v40_capacity_returns_error() {
    let over_l = vec![b'x'; 2954];
    assert_eq!(
        encode_qr_matrix(&over_l, QrErrorCorrection::Low),
        Err(QrEncodeError::PayloadTooLarge { len: 2954, max: 2953, level: QrErrorCorrection::Low })
    );

    let over_m = vec![b'x'; 2332];
    assert_eq!(
        encode_qr_matrix(&over_m, QrErrorCorrection::Medium),
        Err(QrEncodeError::PayloadTooLarge {
            len: 2332,
            max: 2331,
            level: QrErrorCorrection::Medium
        })
    );

    let over_q = vec![b'x'; 1664];
    assert_eq!(
        encode_qr_matrix(&over_q, QrErrorCorrection::Quartile),
        Err(QrEncodeError::PayloadTooLarge {
            len: 1664,
            max: 1663,
            level: QrErrorCorrection::Quartile
        })
    );

    let over_h = vec![b'x'; 1274];
    assert_eq!(
        encode_qr_matrix(&over_h, QrErrorCorrection::High),
        Err(QrEncodeError::PayloadTooLarge {
            len: 1274,
            max: 1273,
            level: QrErrorCorrection::High
        })
    );
}

#[test]
fn qr_error_implements_display_and_error() {
    let err =
        QrEncodeError::PayloadTooLarge { len: 1274, max: 1273, level: QrErrorCorrection::High };
    let msg = err.to_string();
    assert!(msg.contains("1274") && msg.contains("1273") && msg.contains('H'));
    let _: &dyn std::error::Error = &err;
}

#[test]
fn qr_frame_ssr_emits_alert_without_svg_when_payload_exceeds_v40() {
    #[component]
    fn OversizedQrApp() -> Element {
        let oversized = "X".repeat(2954);
        rsx! {
            qr_code::Root {
                value: oversized,
                level: QrErrorCorrection::Low,
                qr_code::Frame {}
            }
        }
    }

    let html = render(OversizedQrApp);
    assert!(html.contains("data-slot=\"qr-frame\""));
    assert!(html.contains("data-error=\"payload-too-large\""));
    assert!(html.contains("role=\"alert\""));
    assert!(!html.contains("<svg"));
}

#[test]
fn code128_rejects_non_ascii_and_control_characters() {
    assert_eq!(
        encode_code128_bars("aéb"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: 'é' })
    );
    assert_eq!(
        encode_code128_bars("a\nb"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: '\n' })
    );
    assert_eq!(
        encode_code128_bars("a\rb"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: '\r' })
    );
    assert_eq!(
        encode_code128_bars("a\tb"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: '\t' })
    );
    assert_eq!(
        encode_code128_bars("a\0b"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: '\0' })
    );
    assert_eq!(
        render_code128_svg("aéb", 32, "#000", "#fff"),
        Err(BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: 'é' })
    );

    let err = BarcodeEncodeError::UnsupportedCharacter { index: 1, ch: 'é' };
    assert!(err.to_string().contains("byte index 1"));
    let _: &dyn std::error::Error = &err;

    assert!(encode_code128_bars(" !\"~09AZaz").is_ok());
}

#[test]
fn barcode_ssr_emits_alert_without_svg_for_unsupported_character() {
    #[component]
    fn BadBarcodeApp() -> Element {
        rsx! { qr_code::Barcode { value: "aéb".to_string() } }
    }

    let html = render(BadBarcodeApp);
    assert!(html.contains("data-slot=\"qr-barcode\""));
    assert!(html.contains("data-error=\"unsupported-character\""));
    assert!(html.contains("role=\"alert\""));
    assert!(!html.contains("<svg"));
}
