//! Rich interactive showcase demos for `pdf_viewer`, `qr_code`, and `video_player`.

use adoreka_kit::ui::pdf_viewer::{self, PdfFitMode, PdfViewMode, use_pdf_viewer};
use adoreka_kit::ui::qr_code::{self, QrErrorCorrection, QrShape, QrStatus, QrTimerStyle};
use adoreka_kit::ui::video_player::{self, use_video_player};
use dioxus::prelude::*;

pub fn render_pdf_viewer(_s: bool) -> Element {
    rsx! {
        pdf_viewer::Root {
            total_pages: 6,
            fit_mode: PdfFitMode::Width,
            view_mode: PdfViewMode::Single,
            style: "flex-direction: column; align-items: stretch; gap: 0.75rem;",
            PdfSheetPreview {}
        }
    }
}

#[component]
fn PdfSheetPreview() -> Element {
    let mut ctx = use_pdf_viewer();
    let page = *ctx.page.read();
    let total = *ctx.total_pages.read();
    let zoom = ctx.zoom_percent();
    let rot = *ctx.rotation.read();
    let sidebar_open = *ctx.sidebar_open.read();

    rsx! {
        div { style: "display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center;",
            pdf_viewer::SidebarToggle { "Thumbnails" }
            pdf_viewer::PrevPageTrigger { "Previous" }
            span { style: "font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-secondary); white-space: nowrap;", "Page {page} / {total}" }
            pdf_viewer::NextPageTrigger { "Next" }
            pdf_viewer::ZoomOutTrigger { "−" }
            span { style: "font-family: var(--kit-font-mono); font-size: 0.75rem; color: var(--kit-fg-secondary); white-space: nowrap;", "{zoom}%" }
            pdf_viewer::ZoomInTrigger { "+" }
            pdf_viewer::RotateTrigger { "Rotate" }
        }
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; width: 100%; min-width: 0;",
            if sidebar_open {
                div { style: "display: flex; flex-wrap: wrap; gap: 0.375rem; align-content: flex-start;",
                    for idx in 1..=total {
                        button {
                            key: "thumb-{idx}",
                            r#type: "button",
                            "data-slot": "button",
                            "data-variant": if page == idx { "primary" } else { "outline" },
                            "data-size": "xs",
                            onclick: move |_| ctx.go_to_page(idx),
                            "P{idx}"
                        }
                    }
                }
            }
            pdf_viewer::Viewport {
                style: "flex: 1; min-width: 14rem; padding: 1.25rem; border: 1px solid var(--kit-border); border-radius: 6px; overflow: auto; justify-content: center;",
                div {
                    style: "width: 100%; max-width: 24rem; padding: 1.25rem; border: 1px solid var(--kit-border); border-radius: 4px; background: var(--kit-surface); color: var(--kit-fg); transform: scale({zoom as f64 / 100.0}) rotate({rot}deg); transform-origin: center; transition: transform 160ms ease; box-shadow: var(--kit-shadow-sm);",
                    div { style: "display: flex; justify-content: space-between; font-size: 0.6875rem; color: var(--kit-fg-muted); border-bottom: 1px solid var(--kit-border); padding-bottom: 0.375rem; margin-bottom: 0.625rem;",
                        span { "ARCHITECTURE SPEC" }
                        span { "p. {page}" }
                    }
                    strong { style: "display: block; font-size: 0.875rem; margin-bottom: 0.375rem;", "Section {page}: Headless Layering" }
                    p { style: "margin: 0; font-size: 0.75rem; line-height: 1.5; color: var(--kit-fg-secondary);",
                        "CSS tokens live inside @layer adoreka.tokens with zero !important rules, full WCAG 2.2 AA contrast, and typed wasm32 guards."
                    }
                }
            }
        }
    }
}

pub fn render_qr_code(_s: bool) -> Element {
    rsx! { QrCodeDemo {} }
}

#[component]
fn QrCodeDemo() -> Element {
    let mut payload = use_signal(|| "https://adoreka.dev/kit".to_owned());
    let mut shape = use_signal(|| QrShape::Square);
    let mut level = use_signal(|| QrErrorCorrection::Medium);
    let mut refreshed = use_signal(|| false);

    let text = payload.read().clone();
    let cur_shape = *shape.read();
    let cur_level = *level.read();
    let is_refreshed = *refreshed.read();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem; width: 100%;",
            div { style: "display: flex; flex-wrap: wrap; gap: 0.625rem; align-items: center;",
                input {
                    r#type: "text",
                    aria_label: "QR code payload",
                    value: "{text}",
                    placeholder: "Enter URL or payload…",
                    style: "flex: 1; min-width: 12rem; min-height: 2.25rem; padding: 0.375rem 0.625rem; border: 1px solid var(--kit-border-strong); border-radius: 6px; background: var(--kit-surface); color: var(--kit-fg); font-size: 0.8125rem;",
                    oninput: move |e| payload.set(e.value()),
                }
                for (lbl, s) in [("Square", QrShape::Square), ("Rounded", QrShape::Rounded), ("Dots", QrShape::Dots)] {
                    button {
                        key: "{lbl}",
                        r#type: "button",
                        "data-slot": "button",
                        "data-variant": if cur_shape == s { "primary" } else { "outline" },
                        "data-size": "xs",
                        onclick: move |_| shape.set(s),
                        "{lbl}"
                    }
                }
                for (lbl, l) in [("L", QrErrorCorrection::Low), ("M", QrErrorCorrection::Medium), ("Q", QrErrorCorrection::Quartile), ("H", QrErrorCorrection::High)] {
                    button {
                        key: "lvl-{lbl}",
                        r#type: "button",
                        "data-slot": "button",
                        "data-variant": if cur_level == l { "secondary" } else { "ghost" },
                        "data-size": "xs",
                        onclick: move |_| level.set(l),
                        "{lbl}"
                    }
                }
            }
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 1rem;",
                qr_code::Root {
                    value: text.clone(),
                    level: cur_level,
                    shape: cur_shape,
                    status: QrStatus::Active,
                    qr_code::Frame { aria_label: "Live QR code".to_owned() }
                    qr_code::Caption { "{cur_shape.as_str()} · ECC {cur_level.as_str()}" }
                    qr_code::Timer { remaining_secs: 28, style_kind: QrTimerStyle::Bar }
                    qr_code::Barcode {
                        value: "ADOREKA-08".to_owned(),
                        aria_label: "Sample Code128 barcode".to_owned(),
                        style: "max-width: 180px;",
                    }
                }
                qr_code::Root {
                    value: text.clone(),
                    level: cur_level,
                    shape: cur_shape,
                    status: if is_refreshed { QrStatus::Active } else { QrStatus::Expired },
                    qr_code::Frame {
                        aria_label: "Dynamic rotating QR code".to_owned(),
                        if !is_refreshed {
                            qr_code::StatusOverlay { "Expired" }
                        }
                    }
                    qr_code::Caption { if is_refreshed { "Refreshed · Active" } else { "Expired · Click Refresh" } }
                    qr_code::SecretKey { value: "JBSW Y3DP EHPK 3PXP".to_owned() }
                    qr_code::Actions {
                        button {
                            r#type: "button",
                            "data-slot": "button",
                            "data-variant": "outline",
                            "data-size": "xs",
                            onclick: move |_| refreshed.set(!is_refreshed),
                            if is_refreshed { "Simulate Expiry" } else { "Refresh Token" }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_video_player(_s: bool) -> Element {
    rsx! {
        video_player::Root {
            duration: 120.0,
            style: "flex-direction: column; align-items: stretch; gap: 0.75rem; width: 100%; box-sizing: border-box;",
            VideoStageContent {}
        }
    }
}

#[component]
fn VideoStageContent() -> Element {
    let mut ctx = use_video_player();
    let playing = *ctx.playing.read();
    let rate = *ctx.playback_rate.read();

    rsx! {
        div {
            style: "position: relative; width: 100%; min-height: 11rem; border-radius: 8px; overflow: hidden; background: linear-gradient(135deg, #0f172a 0%, #1e293b 55%, #0ea5e9 140%); display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.75rem; color: #f8fafc;",
            video_player::Viewport {
                aria_label: "Sample video viewport",
                style: "position: absolute; inset: 0; width: 100%; height: 100%; background: transparent; opacity: 0;",
            }
            span { style: "position: relative; z-index: 1; font-size: 0.6875rem; font-weight: 600; padding: 0.125rem 0.625rem; border-radius: 999px; background: rgba(15, 23, 42, 0.7); border: 1px solid rgba(255, 255, 255, 0.2);",
                if playing { "Playing · {rate:.2}x" } else { "Paused · HD Preview" }
            }
            button {
                r#type: "button",
                aria_label: if playing { "Pause preview" } else { "Play preview" },
                style: "position: relative; z-index: 1; min-width: 3rem; min-height: 3rem; border-radius: 999px; border: 1px solid rgba(255, 255, 255, 0.35); background: rgba(15, 23, 42, 0.8); color: #ffffff; font-size: 1rem; font-weight: 700; cursor: pointer;",
                onclick: move |_| ctx.toggle_play(),
                if playing { "II" } else { "▶" }
            }
            span { style: "position: relative; z-index: 1; font-size: 0.75rem; color: rgba(248, 250, 252, 0.85);", "Adoreka Kit Keynote · 02:00" }
        }
        div { style: "display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center;",
            video_player::PlayTrigger { if playing { "Pause" } else { "Play" } }
            video_player::MuteTrigger { "Mute" }
            video_player::PlaybackRateTrigger { "{rate:.1}x" }
            video_player::PipTrigger { "Picture-in-Picture" }
            video_player::FullscreenTrigger { "Fullscreen" }
            video_player::TimeDisplay {}
        }
        div { style: "display: grid; grid-template-columns: 3.5rem 1fr; align-items: center; gap: 0.5rem;",
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Seek" }
            video_player::SeekBar {}
        }
        div { style: "display: grid; grid-template-columns: 3.5rem 1fr; align-items: center; gap: 0.5rem;",
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "Volume" }
            video_player::VolumeSlider {}
        }
    }
}
