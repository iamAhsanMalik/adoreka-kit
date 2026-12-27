//! Live interactive demos for Media & Workspace (part 2: remaining 6 primitives).

use adoreka_kit::ui::{message_scroller, questionnaire, settings};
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
