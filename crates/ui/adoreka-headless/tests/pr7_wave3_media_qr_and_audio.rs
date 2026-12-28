//! Regression tests for PR 7 Wave 3 media, QR/Code128, PDF, and sound primitives.

use adoreka_headless::primitives::{
    audio_player::{self, AudioTrack},
    pdf_viewer,
    qr_code::{QrErrorCorrection, encode_code128_bars, encode_qr_matrix, render_code128_svg},
    sound,
    video_player::{self, VideoSubtitleTrack},
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn qr_encoder_emits_iso_finder_timing_dark_module_and_scales_versions() {
    let v1 = encode_qr_matrix(b"HELLO WORLD", QrErrorCorrection::Low).unwrap();
    assert_eq!(v1.size, 21);
    // Standard 7x7 finder corners and centers.
    assert!(v1.get(0, 0));
    assert!(v1.get(3, 3));
    assert!(!v1.get(1, 1));
    assert!(v1.get(20, 0));
    assert!(v1.get(0, 20));
    // Standard alternating timing pattern at row 6 and col 6.
    for i in 8..=12 {
        assert_eq!(v1.get(i, 6), i % 2 == 0);
        assert_eq!(v1.get(6, i), i % 2 == 0);
    }
    // Mandatory dark module at (8, 4*v + 9) = (8, 13).
    assert!(v1.get(8, 13));
    // Quiet zone increases SVG viewBox by 8 modules (4 on each side).
    let svg = v1.to_svg("#000", "#fff");
    assert!(svg.contains("viewBox=\"0 0 29 29\""));

    // Larger payload auto-selects Version 2+ (25x25 or larger).
    let long_payload = b"https://adoreka.dev/docs/ui/qr-code?version=auto&parity=iso-18004";
    let larger = encode_qr_matrix(long_payload, QrErrorCorrection::Medium).unwrap();
    assert!(larger.size >= 29);
    assert_eq!((larger.size - 17) % 4, 0);
}

#[test]
fn code128b_encoder_emits_iso_module_width_and_quiet_zone() {
    // Start B (11) + 3 chars (33) + checksum (11) + Stop (13) = 68 modules.
    let (width, bars) = encode_code128_bars("ABC").unwrap();
    assert_eq!(width, 68);
    assert!(bars.len() > 10);
    // Stop pattern ends at x = 68 with final 2-module bar at x = 66.
    assert_eq!(bars.last().copied(), Some((66, 2)));

    let svg = render_code128_svg("ABC", 40, "#000", "#fff").unwrap();
    assert!(svg.contains("viewBox=\"0 0 88 40\""));
}

#[test]
fn audio_video_pdf_and_sound_render_real_media_elements() {
    #[component]
    fn MediaApp() -> Element {
        let tracks = vec![AudioTrack {
            title: "Track 1".to_string(),
            artist: "Adoreka".to_string(),
            src: "https://example.com/audio.mp3".to_string(),
            duration_secs: 180,
        }];
        let subs = vec![
            VideoSubtitleTrack {
                label: "English".to_string(),
                srclang: "en".to_string(),
                src: "https://example.com/en.vtt".to_string(),
            },
            VideoSubtitleTrack {
                label: "Unsafe".to_string(),
                srclang: "xx".to_string(),
                src: "javascript:alert(1)".to_string(),
            },
        ];
        rsx! {
            audio_player::Root { tracks,
                audio_player::PlayTrigger { "Play" }
                audio_player::SeekBar {}
            }
            video_player::Root { duration: 120.0,
                video_player::Viewport {
                    src: Some("https://example.com/video.mp4".to_string()),
                    poster: Some("https://example.com/poster.png".to_string()),
                    subtitles: subs,
                    r#loop: true,
                }
            }
            pdf_viewer::Root { total_pages: 5,
                pdf_viewer::PrevPageTrigger { "Prev" }
                pdf_viewer::NextPageTrigger { "Next" }
                pdf_viewer::Viewport { src: Some("https://example.com/spec.pdf".to_string()) }
            }
            pdf_viewer::Root { total_pages: 1,
                pdf_viewer::Viewport { src: Some("javascript:alert(1)".to_string()) }
            }
            sound::Provider { default_enabled: true,
                sound::Toggle { "Mute" }
            }
        }
    }

    let html = render(MediaApp);
    assert!(html.contains("<audio"));
    assert!(html.contains("src=\"https://example.com/audio.mp3\""));
    assert!(html.contains("<video"));
    assert!(html.contains("<track"));
    assert!(html.contains("https://example.com/en.vtt"));
    assert!(!html.contains("javascript:alert(1)"));
    assert!(html.contains("<iframe"));
    assert!(html.contains("https://example.com/spec.pdf#page=1") && html.contains("zoom=100"));
    assert!(html.contains("data-empty=\"true\""));
    assert!(html.contains("data-sound-enabled=\"true\""));
}
