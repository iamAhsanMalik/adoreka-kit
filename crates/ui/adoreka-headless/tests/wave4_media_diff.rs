//! Wave 4C regression tests for `audio_player`, `video_player`, `pdf_viewer`, `diff`, and
//! `media_lightbox`.

use std::collections::BTreeSet;

use adoreka_headless::primitives::{
    audio_player::{self, AudioTrack, RepeatMode, next_track_index, prev_track_index},
    diff::{
        self, DiffLine, DiffLineKind, DiffMode, SplitDiffRow, compute_line_diff, pair_split_rows,
    },
    media_lightbox::{LightboxItem, MediaLightbox},
    pdf_viewer::{self, MAX_ZOOM, MIN_ZOOM, build_pdf_frame_url, sanitize_zoom},
    video_player::{self, VideoSubtitleTrack},
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn button_tag(doc: &str, slot: &str) -> String {
    let needle = format!("data-slot=\"{slot}\"");
    let (before, after) = doc.split_once(&needle).unwrap_or(("", ""));
    let start = before.rsplit("<button").next().unwrap_or("");
    let end = after.split('>').next().unwrap_or("");
    format!("{start}{needle}{end}")
}

#[component]
fn MaxZoomSetter() -> Element {
    let mut ctx = pdf_viewer::use_pdf_viewer();
    ctx.zoom.set(MAX_ZOOM);
    rsx! {}
}

#[component]
fn MinZoomSetter() -> Element {
    let mut ctx = pdf_viewer::use_pdf_viewer();
    ctx.zoom.set(MIN_ZOOM);
    rsx! {}
}

#[component]
fn NanZoomSetter() -> Element {
    let mut ctx = pdf_viewer::use_pdf_viewer();
    ctx.zoom.set(f64::NAN);
    rsx! {}
}

#[test]
fn pdf_viewer_builds_clean_hash_urls_and_sanitizes_zoom() {
    assert_eq!(
        build_pdf_frame_url("https://example.com/doc.pdf", 3, 125),
        "https://example.com/doc.pdf#page=3&zoom=125"
    );
    assert_eq!(
        build_pdf_frame_url("https://example.com/doc.pdf#", 2, 100),
        "https://example.com/doc.pdf#page=2&zoom=100"
    );
    assert_eq!(
        build_pdf_frame_url("https://example.com/doc.pdf#toolbar=0&navpanes=0", 4, 150),
        "https://example.com/doc.pdf#toolbar=0&navpanes=0&page=4&zoom=150"
    );
    assert_eq!(
        build_pdf_frame_url("https://example.com/doc.pdf#page=9&toolbar=0&zoom=50", 2, 125),
        "https://example.com/doc.pdf#toolbar=0&page=2&zoom=125"
    );
    assert_eq!(build_pdf_frame_url("/files/a.pdf#page=1#extra", 5, 200).matches('#').count(), 1);
    assert_eq!(build_pdf_frame_url("/files/a.pdf", 0, 100), "/files/a.pdf#page=1&zoom=100");

    assert!((sanitize_zoom(f64::NAN) - 1.0).abs() < f64::EPSILON);
    assert!((sanitize_zoom(f64::INFINITY) - 1.0).abs() < f64::EPSILON);
    assert!((sanitize_zoom(f64::NEG_INFINITY) - 1.0).abs() < f64::EPSILON);
    assert!((sanitize_zoom(0.01) - MIN_ZOOM).abs() < f64::EPSILON);
    assert!((sanitize_zoom(99.0) - MAX_ZOOM).abs() < f64::EPSILON);
    assert!((sanitize_zoom(1.5) - 1.5).abs() < f64::EPSILON);
}

#[test]
fn pdf_viewer_viewport_merges_existing_fragment_and_disables_boundary_zoom() {
    fn normal_viewer() -> Element {
        rsx! {
            pdf_viewer::Root {
                total_pages: 5,
                pdf_viewer::ZoomOutTrigger { "Out" }
                pdf_viewer::ZoomInTrigger { "In" }
                pdf_viewer::Viewport { src: Some("/docs/manual.pdf#toolbar=0".to_owned()) }
            }
        }
    }
    fn max_zoom_viewer() -> Element {
        rsx! {
            pdf_viewer::Root {
                total_pages: 3,
                MaxZoomSetter {}
                pdf_viewer::ZoomOutTrigger { "Out" }
                pdf_viewer::ZoomInTrigger { "In" }
            }
        }
    }
    fn min_zoom_viewer() -> Element {
        rsx! {
            pdf_viewer::Root {
                total_pages: 3,
                MinZoomSetter {}
                pdf_viewer::ZoomOutTrigger { "Out" }
                pdf_viewer::ZoomInTrigger { "In" }
            }
        }
    }
    fn nan_zoom_viewer() -> Element {
        rsx! {
            pdf_viewer::Root {
                total_pages: 2,
                NanZoomSetter {}
                pdf_viewer::Viewport { src: Some("/docs/safe.pdf".to_owned()) }
            }
        }
    }

    let html = render(normal_viewer);
    let norm_html = html.replace("&#38;", "&").replace("&amp;", "&");
    assert!(
        norm_html.contains("/docs/manual.pdf#toolbar=0&page=1&zoom=100"),
        "unexpected pdf iframe src in: {html}"
    );
    assert!(html.contains("data-slot=\"pdf-zoom-in\""));
    assert!(html.contains("data-slot=\"pdf-zoom-out\""));
    assert!(!html.contains("disabled="), "default zoom should enable both buttons: {html}");

    let max_html = render(max_zoom_viewer);
    assert!(
        button_tag(&max_html, "pdf-zoom-in").contains("disabled=true"),
        "expected zoom-in disabled at max zoom: {max_html}"
    );
    assert!(
        !button_tag(&max_html, "pdf-zoom-out").contains("disabled"),
        "expected zoom-out enabled at max zoom: {max_html}"
    );

    let min_html = render(min_zoom_viewer);
    assert!(
        button_tag(&min_html, "pdf-zoom-out").contains("disabled=true"),
        "expected zoom-out disabled at min zoom: {min_html}"
    );
    assert!(
        !button_tag(&min_html, "pdf-zoom-in").contains("disabled"),
        "expected zoom-in enabled at min zoom: {min_html}"
    );

    let nan_html = render(nan_zoom_viewer);
    let norm_nan = nan_html.replace("&#38;", "&").replace("&amp;", "&");
    assert!(nan_html.contains("data-zoom=\"100\""), "unexpected zoom attr: {nan_html}");
    assert!(
        norm_nan.contains("/docs/safe.pdf#page=1&zoom=100"),
        "unexpected nan iframe src: {nan_html}"
    );
}

#[test]
fn diff_split_mode_emits_sr_prefixes_and_handles_edge_inputs() {
    fn split_diff_view() -> Element {
        rsx! {
            diff::Root {
                original: "line1\nold_line\nline3".to_owned(),
                modified: "line1\nnew_line\nextra_line\nline3".to_owned(),
                default_mode: DiffMode::Split,
                diff::Body {}
            }
        }
    }

    assert_eq!(compute_line_diff("", ""), Vec::<DiffLine>::new());
    assert_eq!(pair_split_rows(&[]), Vec::<SplitDiffRow>::new());

    let added_only = compute_line_diff("", "alpha\nbeta");
    assert_eq!(added_only.len(), 2);
    assert!(added_only.iter().all(|l| l.kind == DiffLineKind::Added));
    assert_eq!(pair_split_rows(&added_only).len(), 2);

    let removed_only = compute_line_diff("alpha\nbeta", "");
    assert_eq!(removed_only.len(), 2);
    assert!(removed_only.iter().all(|l| l.kind == DiffLineKind::Removed));
    assert_eq!(pair_split_rows(&removed_only).len(), 2);

    let identical = compute_line_diff("same\nline", "same\nline");
    assert!(identical.iter().all(|l| l.kind == DiffLineKind::Context));

    let html = render(split_diff_view);
    assert!(html.contains("data-mode=\"split\""));
    assert!(html.contains("data-slot=\"diff-split-row\""));
    assert!(html.contains("Removed: "));
    assert!(html.contains("Added: "));
    assert!(html.contains("clip-path:inset(50%)"));
}

#[test]
fn audio_player_shuffle_repeat_and_track_children_behave_cleanly() {
    fn audio_view() -> Element {
        rsx! {
            audio_player::Root {
                tracks: vec![AudioTrack {
                    title: "Intro".to_owned(),
                    artist: "Studio".to_owned(),
                    src: "https://example.com/intro.mp3".to_owned(),
                    duration_secs: 120,
                }],
                audio_player::SeekBar { span { "seek-track" } }
                audio_player::VolumeSlider { span { "vol-track" } }
            }
        }
    }

    assert_eq!(next_track_index(0, 0, false), None);
    assert_eq!(prev_track_index(0, 0, true), None);
    assert_eq!(next_track_index(0, 1, true), Some(0));
    assert_eq!(prev_track_index(0, 1, true), Some(0));

    // Sequential wrapping.
    assert_eq!(next_track_index(2, 3, false), Some(0));
    assert_eq!(prev_track_index(0, 3, false), Some(2));

    // Shuffle forms a full-period non-repeating permutation and prev is its exact inverse.
    for len in 2..=12 {
        let mut seen = BTreeSet::new();
        let mut cur = 0usize;
        for _ in 0..len {
            seen.insert(cur);
            let next = next_track_index(cur, len, true).unwrap();
            assert_ne!(next, cur, "shuffle repeated track for len={len}");
            assert_eq!(prev_track_index(next, len, true), Some(cur));
            cur = next;
        }
        assert_eq!(cur, 0, "shuffle did not complete full cycle for len={len}");
        assert_eq!(seen.len(), len, "shuffle missed track(s) for len={len}");
    }

    assert_eq!(RepeatMode::Off.next(), RepeatMode::All);
    assert_eq!(RepeatMode::All.next(), RepeatMode::One);
    assert_eq!(RepeatMode::One.next(), RepeatMode::Off);

    let html = render(audio_view);
    assert!(html.contains("data-slot=\"audio-element\""));
    assert!(html.contains("seek-track"));
    assert!(html.contains("vol-track"));
}

#[test]
fn video_player_renders_captions_pip_attributes_and_track_children() {
    fn video_view() -> Element {
        rsx! {
            video_player::Root {
                duration: 90.0,
                video_player::Viewport {
                    src: Some("https://example.com/demo.mp4".to_owned()),
                    subtitles: vec![
                        VideoSubtitleTrack {
                            label: "English".to_owned(),
                            srclang: "en".to_owned(),
                            src: "https://example.com/en.vtt".to_owned(),
                        },
                        VideoSubtitleTrack {
                            label: "Unsafe".to_owned(),
                            srclang: "xx".to_owned(),
                            src: "javascript:alert(1)".to_owned(),
                        },
                    ],
                }
                video_player::SeekBar { span { "video-seek-fill" } }
                video_player::VolumeSlider { span { "video-vol-fill" } }
            }
        }
    }
    let html = render(video_view);
    assert!(html.contains("data-fullscreen=\"false\""));
    assert!(html.contains("data-pip=\"false\""));
    assert!(html.contains("data-subtitles=\"false\""));
    assert!(html.contains("https://example.com/en.vtt"));
    assert!(!html.contains("javascript:"));
    assert!(html.contains("video-seek-fill"));
    assert!(html.contains("video-vol-fill"));
}

#[test]
fn media_lightbox_merges_caller_attributes_and_exposes_dialog_semantics() {
    fn lightbox_view() -> Element {
        rsx! {
            MediaLightbox {
                open: true,
                id: "custom-lightbox",
                class: "my-lightbox-class",
                "data-custom": "yes",
                items: vec![
                    LightboxItem::video("https://example.com/clip.mp4")
                        .title("Clip")
                        .caption("Demo video"),
                ],
            }
        }
    }
    let html = render(lightbox_view);
    assert!(html.contains("data-slot=\"media-lightbox\""));
    assert!(html.contains("id=\"custom-lightbox\""));
    assert!(html.contains("class=\"my-lightbox-class\""));
    assert!(html.contains("data-custom=\"yes\""));
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("aria-modal=\"true\""));
    assert!(html.contains("data-kind=\"video\""));
    assert!(html.contains("controls"));
}
