//! Live interactive demos for Media & Workspace (part 2: remaining 6 primitives).

use adoreka_kit::ui::pdf_viewer::{self, PdfFitMode, PdfViewMode};
use adoreka_kit::ui::qr_code::{self, QrErrorCorrection, QrShape, QrStatus, QrTimerStyle};
use adoreka_kit::ui::{message_scroller, questionnaire, settings, video_player};
use dioxus::prelude::*;

pub fn render_message_scroller(_s: bool) -> Element {
    rsx! {
        message_scroller::Root { default_at_bottom: true,
            message_scroller::Viewport {
                tabindex: "0",
                style: "max-height: 10rem; overflow-y: auto;",
                message_scroller::List {
                    aria_label: "Conversation messages".to_owned(),
                    for idx in 1..=6 {
                        div {
                            key: "{idx}",
                            style: "padding: 0.5rem; border-bottom: 1px solid var(--kit-border); font-size: 0.8125rem;",
                            "Message #{idx}: Verified zero-violation layout."
                        }
                    }
                }
            }
            message_scroller::JumpToBottom { aria_label: "Jump to latest message".to_owned(), "Latest ↓" }
        }
    }
}

pub fn render_pdf_viewer(_s: bool) -> Element {
    rsx! {
        pdf_viewer::Root {
            total_pages: 12,
            fit_mode: PdfFitMode::Width,
            view_mode: PdfViewMode::Single,
            div { style: "display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin-bottom: 0.5rem;",
                pdf_viewer::SidebarToggle { "Thumbnails" }
                pdf_viewer::PrevPageTrigger { "Previous" }
                pdf_viewer::NextPageTrigger { "Next" }
                pdf_viewer::ZoomOutTrigger { "−" }
                pdf_viewer::ZoomInTrigger { "+" }
                pdf_viewer::RotateTrigger { "Rotate" }
            }
            pdf_viewer::Viewport {
                style: "padding: 1.5rem; border: 1px solid var(--kit-border); border-radius: 6px; text-align: center;",
                "PDF Viewport placeholder (12 pages · Width fit · Single view)"
            }
        }
    }
}

pub fn render_qr_code(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;",
            for (lbl, shape, status) in [
                ("Square / Active", QrShape::Square, QrStatus::Active),
                ("Dots / Active", QrShape::Dots, QrStatus::Active),
                ("Rounded / Expired", QrShape::Rounded, QrStatus::Expired),
            ] {
                qr_code::Root {
                    key: "{lbl}",
                    value: "https://adoreka.dev/kit".to_owned(),
                    level: QrErrorCorrection::Medium,
                    shape,
                    status,
                    qr_code::Frame {
                        aria_label: "{lbl} QR code".to_owned(),
                        if status == QrStatus::Expired {
                            qr_code::StatusOverlay { "Expired" }
                        }
                    }
                    qr_code::Caption { "{lbl}" }
                    qr_code::Timer { remaining_secs: 28, style_kind: QrTimerStyle::Bar }
                    qr_code::SecretKey { value: "JBSW Y3DP EHPK 3PXP".to_owned() }
                    qr_code::Barcode {
                        value: "ADOREKA-08".to_owned(),
                        aria_label: "Sample Code128 barcode".to_owned(),
                        style: "max-width: 180px;",
                    }
                }
            }
        }
    }
}

pub fn render_questionnaire(_s: bool) -> Element {
    rsx! { QuestionnaireDemo {} }
}

#[component]
fn QuestionnaireDemo() -> Element {
    let mut step = use_signal(|| 0usize);
    let mut submitted = use_signal(|| false);
    rsx! {
        questionnaire::Root {
            step: Some(*step.read()),
            total_steps: 2,
            on_step_change: move |next| step.set(next),
            on_submit: move |()| submitted.set(true),
            questionnaire::Header {
                questionnaire::Title { "Quick Onboarding" }
                questionnaire::Description { "Select your primary pillar." }
                questionnaire::Progress { aria_label: "Onboarding progress" }
            }
            questionnaire::Step { index: 0,
                questionnaire::Question { multiple: false, default_value: vec!["ui".to_owned()],
                    questionnaire::Option { value: "ui".to_owned(), "UI Primitives" }
                    questionnaire::Option { value: "charts".to_owned(), "Charts & WorldMap" }
                    questionnaire::Option { value: "grid".to_owned(), "Data Grid" }
                }
            }
            questionnaire::Step { index: 1,
                questionnaire::Question { multiple: true, default_value: vec!["dark".to_owned()],
                    questionnaire::Option { value: "light".to_owned(), "Light theme" }
                    questionnaire::Option { value: "dark".to_owned(), "Dark theme" }
                }
            }
            questionnaire::Navigation {
                questionnaire::Prev { "Back" }
                questionnaire::Next { "Next" }
                questionnaire::Submit { "Finish" }
            }
            if *submitted.read() {
                p { role: "status", style: "font-size: 0.8125rem;", "Submitted!" }
            }
        }
    }
}

pub fn render_settings(_s: bool) -> Element {
    rsx! { SettingsDemo {} }
}

#[component]
fn SettingsDemo() -> Element {
    let mut section = use_signal(|| "general".to_owned());
    let mut auto_save = use_signal(|| true);
    let mut compact_ui = use_signal(|| false);
    let mut reduced_motion = use_signal(|| true);
    let mut email_alerts = use_signal(|| true);

    rsx! {
        settings::Root {
            section: Some(section.read().clone()),
            on_section_change: move |next| section.set(next),
            settings::Search { placeholder: "Search settings…".to_owned() }
            div { class: "ak-settings-body",
                settings::Sidebar {
                    settings::NavItem { section_id: "general".to_owned(), "General" }
                    settings::NavItem { section_id: "appearance".to_owned(), "Appearance" }
                    settings::NavItem { section_id: "notifications".to_owned(), "Notifications" }
                }
                settings::Content {
                    settings::Section { id: "general".to_owned(),
                        settings::Group {
                            settings::Item {
                                div {
                                    settings::ItemTitle { "Auto-save drafts" }
                                    settings::ItemDescription { "Persist workspace edits automatically." }
                                }
                                settings::ItemControl {
                                    adoreka_kit::ui::switch::Root {
                                        aria_label: "Auto-save drafts",
                                        checked: Some(*auto_save.read()),
                                        on_checked_change: move |v| auto_save.set(v),
                                        adoreka_kit::ui::switch::Thumb {}
                                    }
                                }
                            }
                            settings::Item {
                                div {
                                    settings::ItemTitle { "Default locale" }
                                    settings::ItemDescription { "Language used for dates and numbers." }
                                }
                                settings::ItemControl {
                                    span { style: "font-size: 0.75rem; padding: 0.25rem 0.5rem; border: 1px solid var(--kit-border); border-radius: 6px; color: var(--kit-fg);", "English (US)" }
                                }
                            }
                        }
                    }
                    settings::Section { id: "appearance".to_owned(),
                        settings::Group {
                            settings::Item {
                                div {
                                    settings::ItemTitle { "Compact density" }
                                    settings::ItemDescription { "Tighter padding for dense tables." }
                                }
                                settings::ItemControl {
                                    adoreka_kit::ui::switch::Root {
                                        aria_label: "Compact density",
                                        checked: Some(*compact_ui.read()),
                                        on_checked_change: move |v| compact_ui.set(v),
                                        adoreka_kit::ui::switch::Thumb {}
                                    }
                                }
                            }
                            settings::Item {
                                div {
                                    settings::ItemTitle { "Reduced motion" }
                                    settings::ItemDescription { "Respect OS prefers-reduced-motion." }
                                }
                                settings::ItemControl {
                                    adoreka_kit::ui::switch::Root {
                                        aria_label: "Reduced motion",
                                        checked: Some(*reduced_motion.read()),
                                        on_checked_change: move |v| reduced_motion.set(v),
                                        adoreka_kit::ui::switch::Thumb {}
                                    }
                                }
                            }
                        }
                    }
                    settings::Section { id: "notifications".to_owned(),
                        settings::Group {
                            settings::Item {
                                div {
                                    settings::ItemTitle { "Email summaries" }
                                    settings::ItemDescription { "Weekly digest of deployments and alerts." }
                                }
                                settings::ItemControl {
                                    adoreka_kit::ui::switch::Root {
                                        aria_label: "Email summaries",
                                        checked: Some(*email_alerts.read()),
                                        on_checked_change: move |v| email_alerts.set(v),
                                        adoreka_kit::ui::switch::Thumb {}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn render_video_player(_s: bool) -> Element {
    rsx! {
        video_player::Root { duration: 120.0,
            video_player::Viewport {
                aria_label: "Sample video viewport",
                style: "width: 100%; max-height: 160px; background: var(--kit-muted); border-radius: 6px;",
            }
            div { style: "display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; margin-top: 0.5rem;",
                video_player::PlayTrigger { "Play" }
                video_player::MuteTrigger { "Mute" }
                video_player::PlaybackRateTrigger { "1x" }
                video_player::PipTrigger { "Picture-in-Picture" }
                video_player::FullscreenTrigger { "Fullscreen" }
                video_player::TimeDisplay {}
            }
            div { style: "display: flex; flex-direction: column; gap: 0.5rem; margin-top: 0.5rem;",
                video_player::SeekBar {}
                video_player::VolumeSlider {}
            }
        }
    }
}
