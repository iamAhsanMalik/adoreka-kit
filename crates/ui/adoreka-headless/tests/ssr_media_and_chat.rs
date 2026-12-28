//! Unit and SSR WAI-ARIA tests for Wave 3A-4 media, messaging, markdown, QR, and settings primitives.

use adoreka_headless::prelude::*;
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn pure_helpers_for_list_chat_media_markdown_sound_and_qr() {
    assert!(matches_list_query("doc", "Adoreka Docs"));
    assert!(!matches_list_query("xyz", "Adoreka Docs"));
    assert!(is_at_bottom(480.0, 200.0, 700.0, 25.0));
    assert!(!is_at_bottom(100.0, 200.0, 700.0, 25.0));

    assert_eq!(toggle_answer(&["a".into()], "b", false), vec!["b".to_string()]);
    assert_eq!(toggle_answer(&["a".into()], "b", true), vec!["a".to_string(), "b".to_string()]);
    assert_eq!(toggle_answer(&["a".into(), "b".into()], "a", true), vec!["b".to_string()]);

    assert!(sanitize_pdf_url("https://example.com/a.pdf").is_some());
    assert!(sanitize_pdf_url("javascript:alert(1)").is_none());
    assert!(sanitize_media_url("https://cdn.example.com/v.mp4").is_some());
    assert!(sanitize_media_url("data:text/html,x").is_none());
    assert_eq!(format_media_time(65.0), "01:05");
    assert_eq!(format_media_time(3665.0), "1:01:05");

    assert_eq!(slugify_heading("Hello, World!"), "hello-world");
    assert!(is_safe_markdown_url("https://example.com"));
    assert!(!is_safe_markdown_url("javascript:void(0)"));
    let md = "# Intro\n> [!NOTE] Important\n- Item\n```rs\nfn main() {}\n```";
    let blocks = parse_markdown_blocks(md);
    assert!(blocks.len() >= 4);
    assert_eq!(extract_toc(md).len(), 1);
    let spans = parse_inline_spans("Use `rsx!` and **bold** [docs](https://example.com)");
    assert!(spans.iter().any(|s| matches!(s, InlineSpan::Link { .. })));

    let tuned =
        SoundTuner { gain: 9.0, frequency_hz: 10.0, duration_ms: 5, waveform: SoundWaveform::Sine }
            .sanitized();
    assert!((tuned.gain - 1.0).abs() < 1e-5);
    assert!((tuned.frequency_hz - 80.0).abs() < 1e-5);
    assert_eq!(tuned.duration_ms, 10);
    assert_eq!(SoundProfile::parse("CRISP"), Some(SoundProfile::Crisp));

    let wifi_sample: String = ('a'..='d').collect();
    assert_eq!(
        QrPayload::wifi("Net", &wifi_sample, "WPA"),
        format!("WIFI:T:WPA;S:Net;P:{wifi_sample};;")
    );
    let totp_sample: String = ('A'..='D').collect();
    assert!(QrPayload::totp("Adoreka", "dev", &totp_sample).starts_with("otpauth://totp/"));
    let mat = encode_qr_matrix(b"hello", QrErrorCorrection::Medium).unwrap();
    assert_eq!(mat.size, 21);
    assert!(mat.get(0, 0));
    assert!(mat.to_svg("#000", "#fff").contains("<svg"));
    let (w, bars) = encode_code128_bars("12345").unwrap();
    assert!(w > 0 && !bars.is_empty());
    assert!(render_code128_svg("123", 24, "#000", "#fff").unwrap().contains("<rect"));
}

#[test]
fn ssr_chat_list_and_display_primitives() {
    #[component]
    fn App() -> Element {
        rsx! {
            attachment::List {
                attachment::Item {
                    status: AttachmentStatus::Uploading,
                    attachment::Preview { "PDF" }
                    attachment::Name { "report.pdf" }
                    attachment::Meta { "1.2 MB" }
                    attachment::Progress { value: 60.0 }
                    attachment::Remove { "x" }
                }
            }
            bubble::Root {
                placement: BubblePlacement::End,
                variant: BubbleVariant::Filled,
                bubble::Avatar { "A" }
                bubble::Header { "You" }
                bubble::Content { "Hi" }
                bubble::Footer { "Now" }
                bubble::Typing {}
            }
            image::Root {
                image::Img { src: "/logo.png", alt: "Logo" }
                image::Loading { "Loading..." }
                image::Fallback { "No image" }
            }
            list::Root {
                list::Search {}
                list::Content {
                    list::Section {
                        list::SectionHeader { "Items" }
                        list::Item { filter_text: Some("alpha".to_string()), "Alpha" }
                        list::SectionFooter { "1 item" }
                    }
                    list::Empty { "None" }
                }
            }
            marker::Root {
                variant: MarkerVariant::Success,
                marker::Icon { "ok" }
                marker::Label { "Live" }
                marker::Badge { "3" }
            }
            message::Root {
                role_kind: MessageRole::Assistant,
                status: MessageStatus::Delivered,
                message::Header { message::Author { "AI" } message::Timestamp { "10:00" } }
                message::Content { "Done" }
                message::Actions { message::Action { "Copy" } }
            }
            message_scroller::Root {
                message_scroller::Viewport { message_scroller::List { "Msg" } }
                message_scroller::JumpToBottom { "Latest" }
            }
            text_view::Root {
                text_view::Content { source: "# Title\nBody" }
                text_view::CodeBlock { language: Some("rust".to_string()), "let x = 1;" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("data-slot=\"attachment-item\"") && html.contains("report.pdf"));
    assert!(html.contains("data-slot=\"bubble-typing\"") && html.contains("role=\"status\""));
    assert!(html.contains("alt=\"Logo\"") && html.contains("data-slot=\"image-loading\""));
    assert!(html.contains("data-slot=\"list-search\"") && html.contains("Alpha"));
    assert!(html.contains("data-slot=\"marker\"") && html.contains("Live"));
    assert!(html.contains("data-slot=\"message\"") && html.contains("Copy"));
    assert!(html.contains("role=\"log\"") && html.contains("aria-live=\"polite\""));
    assert!(html.contains("data-slot=\"text-view-code\"") && html.contains("Title"));
}

#[test]
fn ssr_forms_settings_sound_and_media_primitives() {
    #[component]
    fn App() -> Element {
        let track = AudioTrack {
            title: "Demo".into(),
            artist: "Adoreka".into(),
            src: "https://example.com/a.mp3".into(),
            duration_secs: 120,
        };
        rsx! {
            questionnaire::Root {
                total_steps: 2,
                questionnaire::Header {
                    questionnaire::Title { "Survey" }
                    questionnaire::Description { "Quick feedback" }
                    questionnaire::Progress {}
                }
                questionnaire::Step {
                    index: 0,
                    questionnaire::Question {
                        questionnaire::Option { value: "yes", "Yes" }
                    }
                }
                questionnaire::Navigation {
                    questionnaire::Prev { "Back" }
                    questionnaire::Next { "Next" }
                    questionnaire::Submit { "Send" }
                }
            }
            settings::Root {
                default_section: "general",
                settings::Search {}
                settings::Sidebar { settings::NavItem { section_id: "general", "General" } }
                settings::Content {
                    settings::Section {
                        id: "general",
                        settings::Group {
                            settings::Item {
                                settings::ItemTitle { "Theme" }
                                settings::ItemDescription { "Choose mode" }
                                settings::ItemControl { "Toggle" }
                            }
                        }
                    }
                }
            }
            sound::Provider { sound::Region { sound::Toggle { "Audio" } } }
            pdf_viewer::Root {
                total_pages: 5,
                pdf_viewer::PrevPageTrigger { "<" }
                pdf_viewer::NextPageTrigger { ">" }
                pdf_viewer::ZoomInTrigger { "+" }
                pdf_viewer::ZoomOutTrigger { "-" }
                pdf_viewer::RotateTrigger { "R" }
                pdf_viewer::SidebarToggle { "S" }
                pdf_viewer::Viewport { src: Some("https://example.com/doc.pdf".to_string()) }
            }
            markdown::Root { source: "## Guide\n> [!TIP] Clean" }
            audio_player::Root {
                tracks: vec![track],
                audio_player::PlayTrigger { "Play" }
                audio_player::MuteTrigger { "Mute" }
                audio_player::PrevTrigger { "<" }
                audio_player::NextTrigger { ">" }
                audio_player::ShuffleTrigger { "Shuf" }
                audio_player::RepeatTrigger { "Rep" }
                audio_player::SeekBar {}
                audio_player::VolumeSlider {}
            }
            video_player::Root {
                duration: 90.0,
                video_player::Viewport { src: Some("https://example.com/v.mp4".to_string()) }
                video_player::PlayTrigger { "Play" }
                video_player::MuteTrigger { "Mute" }
                video_player::PlaybackRateTrigger {}
                video_player::FullscreenTrigger { "FS" }
                video_player::PipTrigger { "PiP" }
                video_player::SeekBar {}
                video_player::VolumeSlider {}
                video_player::TimeDisplay {}
            }
            qr_code::Root {
                value: "https://example.com",
                qr_code::Frame { qr_code::Overlay { "A" } }
                qr_code::Caption { "Scan" }
                qr_code::StatusOverlay { "Active" }
                qr_code::Timer { remaining_secs: 30 }
                qr_code::Barcode { value: "1234" }
                qr_code::SecretKey { value: "JBSWY3DPEHPK3PXP" }
                qr_code::Actions { "Copy" }
            }
        }
    }
    let html = render_element(rsx! { App {} });
    assert!(html.contains("data-slot=\"questionnaire\"") && html.contains("Survey"));
    assert!(html.contains("data-slot=\"settings-sidebar\"") && html.contains("General"));
    assert!(
        html.contains("data-slot=\"sound-toggle\"") && html.contains("data-slot=\"pdf-viewport\"")
    );
    assert!(html.contains("data-slot=\"markdown-callout\"") && html.contains("Clean"));
    assert!(
        html.contains("data-slot=\"audio-player\"") && html.contains("data-slot=\"audio-seek\"")
    );
    assert!(html.contains("data-slot=\"video-player\"") && html.contains("00:00 / 01:30"));
    assert!(html.contains("data-slot=\"qr-frame\"") && html.contains("data-slot=\"qr-barcode\""));
}
