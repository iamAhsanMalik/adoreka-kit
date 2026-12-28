//! Regression tests for PR #61 Group 61D (media, workspace, tree, time, and theme primitives).

use std::collections::HashSet;

use adoreka_headless::primitives::{
    audio_player::{self, AudioTrack, RepeatMode, ended_next_track},
    diff, dock,
    media_lightbox::{LightboxItem, LightboxMediaKind, MediaLightbox},
    message_scroller, pdf_viewer, theme,
    theme_toggle::{ThemeToggle, ThemeToggleVariant},
    time_field::{self, TimeValue},
    tree_view,
};
use dioxus::prelude::*;

fn render_after_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn tree_view_auto_derives_nested_aria_levels_and_accepts_explicit_level() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            let mut expanded = HashSet::new();
            expanded.insert("src".to_string());
            expanded.insert("sub".to_string());
            rsx! {
                tree_view::Root { default_expanded: expanded,
                    tree_view::Item { id: "src",
                        tree_view::Trigger { "src" }
                        tree_view::Content {
                            tree_view::Item { id: "sub",
                                tree_view::Trigger { "sub" }
                                tree_view::Content {
                                    tree_view::Item { id: "leaf",
                                        tree_view::Trigger { "leaf.rs" }
                                    }
                                }
                            }
                            tree_view::Item { id: "explicit", level: 2,
                                tree_view::Trigger { "explicit.rs" }
                            }
                        }
                    }
                }
            }
        }),
        2,
    );
    assert!(html.contains(r#"aria-level="1""#), "root should default to level 1: {html}");
    assert!(html.contains(r#"aria-level="2""#), "child should derive level 2: {html}");
    assert!(html.contains(r#"aria-level="3""#), "grandchild should derive level 3: {html}");
}

#[test]
fn audio_player_repeat_off_advances_tracks_until_final_track() {
    assert_eq!(ended_next_track(0, 3, RepeatMode::Off, false), Some(1));
    assert_eq!(ended_next_track(1, 3, RepeatMode::Off, false), Some(2));
    assert_eq!(ended_next_track(2, 3, RepeatMode::Off, false), None);
    assert_eq!(ended_next_track(0, 1, RepeatMode::Off, false), None);
    assert_eq!(ended_next_track(0, 0, RepeatMode::Off, false), None);
    assert_eq!(ended_next_track(2, 3, RepeatMode::All, false), Some(0));
    assert_eq!(ended_next_track(1, 3, RepeatMode::One, false), Some(1));
}

#[test]
fn audio_player_formatted_time_guards_non_finite_and_seek_increments_nonce() {
    let mut dom = VirtualDom::new(|| {
        let tracks = vec![AudioTrack {
            title: "One".into(),
            artist: "Artist".into(),
            src: "https://example.com/a.mp3".into(),
            duration_secs: 120,
        }];
        rsx! {
            audio_player::Root { tracks,
                AudioProbe {}
            }
        }
    });
    let _ = dom.rebuild_to_vec();

    #[component]
    fn AudioProbe() -> Element {
        let mut ctx = audio_player::use_audio_player();
        ctx.current_time.set(f64::INFINITY);
        assert_eq!(ctx.formatted_time(), "00:00");
        ctx.current_time.set(f64::NAN);
        assert_eq!(ctx.formatted_time(), "00:00");
        let n0 = *ctx.seek_nonce.read();
        ctx.seek(0.2);
        let n1 = *ctx.seek_nonce.read();
        ctx.seek(0.0);
        let n2 = *ctx.seek_nonce.read();
        assert_eq!(n1, n0 + 1);
        assert_eq!(n2, n1 + 1);
        assert!(ctx.current_time.read().abs() <= f64::EPSILON);
        rsx! {}
    }
}

#[test]
fn pdf_viewer_merges_fragment_params_case_insensitively() {
    let merged = pdf_viewer::build_pdf_frame_url(
        "https://example.com/doc.pdf#PAGE=9&toolbar=0&Zoom=150&navpanes=0",
        3,
        125,
    );
    assert_eq!(merged, "https://example.com/doc.pdf#toolbar=0&navpanes=0&page=3&zoom=125");
}

#[test]
fn theme_toggle_light_dark_branches_on_resolved_mode_and_omits_binary_pressed() {
    assert_eq!(theme::next_light_dark_mode(theme::ThemeMode::Dark), theme::ThemeMode::Light);
    assert_eq!(theme::next_light_dark_mode(theme::ThemeMode::Light), theme::ThemeMode::Dark);
    assert_eq!(theme::next_light_dark_mode(theme::ThemeMode::System), theme::ThemeMode::Dark);

    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                ThemeToggle {
                    default_mode: theme::ThemeMode::System,
                    toggle_variant: ThemeToggleVariant::Icon,
                }
            }
        }),
        1,
    );
    assert!(
        !html.contains("aria-pressed="),
        "3-state ThemeToggle cycle button must not emit binary aria-pressed: {html}"
    );
}

#[test]
fn time_value_normalizes_hour_12_and_is_pm() {
    let h24 = TimeValue { hour: 24, minute: 0, second: 0 };
    assert_eq!(h24.hour_12(), 12);
    assert!(!h24.is_pm());

    let h25 = TimeValue { hour: 25, minute: 0, second: 0 };
    assert_eq!(h25.hour_12(), 1);
    assert!(!h25.is_pm());

    let h36 = TimeValue { hour: 36, minute: 0, second: 0 };
    assert_eq!(h36.hour_12(), 12);
    assert!(h36.is_pm());

    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                time_field::Root { default_value: TimeValue::new(15, 5, 0), hour_12: true,
                    time_field::Period {}
                }
            }
        }),
        1,
    );
    assert!(html.contains(r#"aria-label="PM, period""#), "Period must announce PM: {html}");
}

#[test]
fn dock_default_split_is_valid_and_omits_aria_controls_without_panel() {
    assert_eq!(dock::DockLayoutState::default().split_pct, 50);
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                dock::Root {
                    dock::Pane { id: "no-panel",
                        dock::Header {
                            dock::TabList {
                                dock::Tab { active: true, "Files" }
                            }
                        }
                    }
                }
            }
        }),
        2,
    );
    assert!(
        !html.contains("aria-controls="),
        "active dock tab must omit dangling aria-controls when Panel is absent: {html}"
    );
}

#[test]
fn diff_stats_uses_group_role_and_media_lightbox_dialog_is_focusable() {
    let diff_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                diff::Root { original: "a\nb", modified: "a\nc",
                    diff::Header { diff::Stats {} }
                }
            }
        }),
        1,
    );
    assert!(
        diff_html.contains(r#"role="group""#) && diff_html.contains(r#"data-slot="diff-stats""#),
        "diff::Stats must expose role=group with aria-label: {diff_html}"
    );

    let lb_html = render_after_ticks(
        VirtualDom::new(|| {
            let items = vec![LightboxItem {
                src: "https://example.com/clip.mp4".into(),
                kind: LightboxMediaKind::Video,
                title: Some("Demo clip".into()),
                alt: None,
                caption: None,
                download_href: None,
                code_preview: None,
                archive_entries: Vec::new(),
                meta: None,
                thumb: None,
            }];
            rsx! { MediaLightbox { open: true, items } }
        }),
        1,
    );
    assert!(
        lb_html.contains(r#"role="dialog""#) && lb_html.contains(r#"tabindex="-1""#),
        "MediaLightbox dialog must include tabindex=-1: {lb_html}"
    );

    let msg_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                message_scroller::Root {
                    message_scroller::Viewport { id: "chat-vp",
                        message_scroller::List { "Hello" }
                    }
                }
            }
        }),
        1,
    );
    assert!(
        msg_html.contains(r#"id="chat-vp""#),
        "Viewport should preserve explicit id: {msg_html}"
    );
}
