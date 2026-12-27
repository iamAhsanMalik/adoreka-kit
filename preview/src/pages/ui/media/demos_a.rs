//! Live interactive demos for Media & Workspace (part 1: first 7 primitives).

use adoreka_kit::ui::attachment::{self, AttachmentStatus};
use adoreka_kit::ui::audio_player::{self, AudioTrack};
use adoreka_kit::ui::bubble::{self, BubblePlacement, BubbleVariant};
use adoreka_kit::ui::carousel::{self, CarouselOrientation};
use adoreka_kit::ui::message::{self, MessageRole, MessageStatus};
use adoreka_kit::ui::{editor, image};
use dioxus::prelude::*;

const SAMPLE_IMAGE_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='140' viewBox='0 0 320 140'%3E%3Cdefs%3E%3ClinearGradient id='g' x1='0' y1='0' x2='1' y2='1'%3E%3Cstop offset='0%25' stop-color='%232563eb'/%3E%3Cstop offset='100%25' stop-color='%230ea5e9'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width='320' height='140' rx='8' fill='url(%23g)'/%3E%3Ctext x='50%25' y='52%25' text-anchor='middle' dominant-baseline='middle' fill='%23ffffff' font-family='sans-serif' font-size='18' font-weight='600'%3EAdoreka Kit Preview%3C/text%3E%3C/svg%3E";

pub fn render_attachment(_s: bool) -> Element {
    rsx! {
        attachment::List {
            aria_label: "Uploaded project files".to_owned(),
            for (name, meta, status, pct) in [
                ("spec.pdf", "Pending · 420 KB", AttachmentStatus::Pending, 0.0),
                ("metrics.csv", "Uploading · 68%", AttachmentStatus::Uploading, 68.0),
                ("bundle.wasm", "Ready · 1.2 MB", AttachmentStatus::Ready, 100.0),
                ("broken.zip", "Error · Retry", AttachmentStatus::Error, 24.0),
            ] {
                attachment::Item { key: "{name}", status,
                    attachment::Preview { "DOC" }
                    attachment::Name { "{name}" }
                    attachment::Meta { "{meta}" }
                    attachment::Progress { value: pct, aria_label: "{name} upload progress" }
                    attachment::Remove { aria_label: "Remove {name}".to_owned(), "×" }
                }
            }
        }
    }
}

pub fn render_audio_player(_s: bool) -> Element {
    let tracks = vec![
        AudioTrack {
            title: "Rust Symphony".to_owned(),
            artist: "Adoreka Studio".to_owned(),
            src: String::new(),
            duration_secs: 185,
        },
        AudioTrack {
            title: "Zero Unsafe Blues".to_owned(),
            artist: "Borrow Checker".to_owned(),
            src: String::new(),
            duration_secs: 214,
        },
    ];
    rsx! {
        audio_player::Root {
            tracks,
            style: "max-width: 30rem; width: 100%; min-width: 0;",
            div { style: "display: flex; align-items: center; justify-content: space-between; gap: 0.5rem; flex-wrap: wrap;",
                div { style: "display: flex; align-items: center; gap: 0.75rem; min-width: 0;",
                    div {
                        style: "width: 2.5rem; height: 2.5rem; flex-shrink: 0; border-radius: 6px; background: var(--kit-surface-hover); border: 1px solid var(--kit-border); display: flex; align-items: center; justify-content: center; font-size: 0.75rem; font-weight: 700; color: var(--kit-fg);",
                        "AS"
                    }
                    div { style: "display: flex; flex-direction: column; gap: 0.125rem; min-width: 0;",
                        strong { style: "font-size: 0.875rem; color: var(--kit-fg);", "Rust Symphony" }
                        span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Adoreka Studio · Track 1 of 2" }
                    }
                }
                span { style: "font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-muted); white-space: nowrap;", "00:00 / 03:05" }
            }
            div { style: "display: flex; align-items: center; gap: 0.5rem; flex-wrap: wrap;",
                audio_player::PrevTrigger { "Previous" }
                audio_player::PlayTrigger { "Play" }
                audio_player::NextTrigger { "Next" }
                audio_player::ShuffleTrigger { "Shuffle" }
                audio_player::RepeatTrigger { "Repeat" }
                audio_player::MuteTrigger { "Mute" }
            }
            div { style: "display: grid; grid-template-columns: 3.5rem 1fr auto; align-items: center; gap: 0.5rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Seek" }
                audio_player::SeekBar {}
                span { style: "font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-muted);", "0:00" }
            }
            div { style: "display: grid; grid-template-columns: 3.5rem 1fr auto; align-items: center; gap: 0.5rem;",
                span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Volume" }
                audio_player::VolumeSlider {}
                span { style: "font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-muted);", "80%" }
            }
        }
    }
}

pub fn render_bubble(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            bubble::Root { placement: BubblePlacement::Start, variant: BubbleVariant::Default,
                bubble::Avatar { "AI" }
                bubble::Header { "Assistant · 09:40" }
                bubble::Content { "All 110 UI component docs are ready for review." }
                bubble::Footer { "Default / Start" }
            }
            bubble::Root { placement: BubblePlacement::End, variant: BubbleVariant::Filled,
                bubble::Header { "You · 09:41" }
                bubble::Content { "Awesome — run the full WCAG 2.2 AA sweep next." }
                bubble::Footer { "Filled / End" }
            }
            bubble::Root { placement: BubblePlacement::Start, variant: BubbleVariant::Outline,
                bubble::Content { "Outline variant with typing indicator." }
                bubble::Typing { label: "Assistant is typing…".to_owned() }
            }
        }
    }
}

pub fn render_carousel(_s: bool) -> Element {
    rsx! { CarouselDemo {} }
}

#[component]
fn CarouselDemo() -> Element {
    let mut active = use_signal(|| 0usize);
    rsx! {
        carousel::Root {
            active_index: Some(*active.read()),
            loop_slides: true,
            orientation: CarouselOrientation::Horizontal,
            aria_label: "Feature highlights".to_owned(),
            on_index_change: move |idx| active.set(idx),
            carousel::Viewport {
                carousel::Track {
                    for (idx, title) in ["1 · Charts & 3D WorldMap", "2 · Headless Data Grid", "3 · 105 UI Primitives"].into_iter().enumerate() {
                        carousel::Slide { key: "{idx}", index: idx,
                            div { style: "padding: 1.25rem; border-radius: 6px; border: 1px solid var(--kit-border);", "{title}" }
                        }
                    }
                }
            }
            div { style: "display: flex; align-items: center; gap: 0.5rem; margin-top: 0.5rem; flex-wrap: wrap;",
                carousel::Previous { "Previous" }
                carousel::Indicators {
                    for idx in 0..3 {
                        carousel::Indicator { key: "{idx}", index: idx }
                    }
                }
                carousel::Next { "Next" }
            }
        }
    }
}

pub fn render_editor(_s: bool) -> Element {
    rsx! {
        editor::Root {
            default_value: "fn main() {\n    println!(\"hello adoreka\");\n}\n".to_owned(),
            editor::Toolbar { "main.rs · Rust 2024" }
            editor::Body {
                editor::Gutter {}
                editor::Input { aria_label: "Code editor input".to_owned() }
            }
            editor::Status {}
        }
    }
}

pub fn render_image(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
            image::Root {
                image::Img {
                    src: SAMPLE_IMAGE_SVG.to_owned(),
                    alt: "Adoreka Kit gradient preview card".to_owned(),
                    style: "max-width: 100%; border-radius: 6px;",
                }
                image::Loading { "Loading preview…" }
                image::Fallback { "Image unavailable" }
            }
        }
    }
}

pub fn render_message(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.75rem;",
            for (role_kind, author, status, text) in [
                (MessageRole::User, "Alex", MessageStatus::Sent, "Check bundle size budget."),
                (MessageRole::Assistant, "Adoreka Bot", MessageStatus::Delivered, "WASM bundle is well under threshold."),
                (MessageRole::System, "System", MessageStatus::Sending, "Syncing documentation registry…"),
            ] {
                message::Root { key: "{author}", role_kind, status,
                    message::Header {
                        message::Author { "{author}" }
                        message::Timestamp { datetime: Some("2026-12-27T09:00:00Z".to_owned()), "09:00" }
                    }
                    message::Content { "{text}" }
                    message::Actions {
                        message::Action { "Copy" }
                        message::Action { "Reply" }
                    }
                }
            }
        }
    }
}
