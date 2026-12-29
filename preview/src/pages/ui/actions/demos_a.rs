//! Live variant demos for Actions & Form Controls (part 1: first 9 primitives).

use adoreka_kit::ui::{checkbox, choice_cards, copy_button, field, fieldset};
use dioxus::prelude::*;

pub fn render_checkbox(_s: bool) -> Element {
    rsx! { CheckboxDemo {} }
}

#[component]
fn CheckboxGlyph(indeterminate: bool) -> Element {
    if indeterminate {
        rsx! {
            svg {
                width: "12", height: "12", view_box: "0 0 16 16", fill: "none",
                stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round",
                "aria-hidden": "true",
                line { x1: "3.5", y1: "8", x2: "12.5", y2: "8" }
            }
        }
    } else {
        rsx! {
            svg {
                width: "12", height: "12", view_box: "0 0 16 16", fill: "none",
                stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                "aria-hidden": "true",
                polyline { points: "3.5 8.5 6.5 11.5 12.5 4.5" }
            }
        }
    }
}

#[component]
fn CheckboxDemo() -> Element {
    let mut email = use_signal(|| true);
    let mut sms = use_signal(|| false);
    let mut push = use_signal(|| true);

    let selected_count =
        usize::from(*email.read()) + usize::from(*sms.read()) + usize::from(*push.read());
    let parent_state = match selected_count {
        0 => checkbox::CheckboxState::Unchecked,
        3 => checkbox::CheckboxState::Checked,
        _ => checkbox::CheckboxState::Indeterminate,
    };

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.25rem; width: 100%;",
            div { style: "display: flex; flex-wrap: wrap; gap: 1rem; align-items: center;",
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                    checkbox::Root { default_checked: checkbox::CheckboxState::Unchecked, aria_label: "Unchecked",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Unchecked"
                }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                    checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: "Checked",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Checked"
                }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                    checkbox::Root { default_checked: checkbox::CheckboxState::Indeterminate, aria_label: "Indeterminate",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: true } }
                    }
                    "Indeterminate"
                }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; opacity: 0.6;",
                    checkbox::Root { disabled: true, default_checked: checkbox::CheckboxState::Checked, aria_label: "Disabled checked",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Disabled"
                }
            }
            div { style: "display: flex; flex-direction: column; gap: 0.6rem; padding: 0.85rem 1rem; border-radius: var(--kit-radius, 8px); border: 1px solid var(--kit-border, currentColor);",
                label { style: "display: inline-flex; gap: 0.55rem; align-items: center; font-weight: 600; cursor: pointer;",
                    checkbox::Root {
                        checked: Some(parent_state),
                        aria_label: "Select all notification channels",
                        on_checked_change: move |next| {
                            let all = next == checkbox::CheckboxState::Checked;
                            email.set(all);
                            sms.set(all);
                            push.set(all);
                        },
                        checkbox::Indicator {
                            CheckboxGlyph { indeterminate: parent_state == checkbox::CheckboxState::Indeterminate }
                        }
                    }
                    "Notification channels ({selected_count}/3)"
                }
                div { style: "display: flex; flex-wrap: wrap; gap: 1rem; padding-left: 1.5rem;",
                    label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                        checkbox::Root {
                            checked: Some(if *email.read() { checkbox::CheckboxState::Checked } else { checkbox::CheckboxState::Unchecked }),
                            aria_label: "Email alerts",
                            on_checked_change: move |next| email.set(next == checkbox::CheckboxState::Checked),
                            checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                        }
                        "Email"
                    }
                    label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                        checkbox::Root {
                            checked: Some(if *sms.read() { checkbox::CheckboxState::Checked } else { checkbox::CheckboxState::Unchecked }),
                            aria_label: "SMS alerts",
                            on_checked_change: move |next| sms.set(next == checkbox::CheckboxState::Checked),
                            checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                        }
                        "SMS"
                    }
                    label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                        checkbox::Root {
                            checked: Some(if *push.read() { checkbox::CheckboxState::Checked } else { checkbox::CheckboxState::Unchecked }),
                            aria_label: "Push alerts",
                            on_checked_change: move |next| push.set(next == checkbox::CheckboxState::Checked),
                            checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                        }
                        "Push"
                    }
                }
            }
        }
    }
}

pub fn render_choice_cards(_s: bool) -> Element {
    rsx! { ChoiceCardsDemo {} }
}

#[component]
fn ChoiceCardsDemo() -> Element {
    let mut plan = use_signal(|| "pro".to_owned());
    let opts = vec![
        choice_cards::ChoiceCardOption::new("hobby", "Hobby")
            .description("Free forever for side projects"),
        choice_cards::ChoiceCardOption::new("pro", "Pro")
            .description("Priority support & analytics")
            .badge("Popular"),
        choice_cards::ChoiceCardOption::new("enterprise", "Enterprise")
            .description("SSO, audit logs, SLA")
            .badge("Custom"),
    ];
    rsx! {
        choice_cards::ChoiceCards {
            options: opts,
            value: plan.read().clone(),
            columns: 3,
            on_change: move |v: String| plan.set(v),
        }
        p { style: "margin: 0; font-size: 0.75rem; color: var(--kit-fg-secondary);", "Selected plan: {plan.read()}" }
    }
}

pub fn render_copy_button(_s: bool) -> Element {
    rsx! { CopyButtonDemo {} }
}

#[component]
fn CopyButtonDemo() -> Element {
    let mut status = use_signal(|| "Click to copy CLI command".to_owned());
    let cmd = "cargo add adoreka-kit --no-default-features --features ui-full";
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.65rem; align-items: flex-start;",
            div { class: "ak-copy-bar",
                code { "{cmd}" }
                copy_button::CopyButton {
                    text: cmd,
                    label: "Copy",
                    copied_label: "Copied ✓",
                    on_copied: move |_| status.set("Copied install command to clipboard".to_owned()),
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{status.read()}" }
        }
    }
}

pub fn render_field(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem; width: 100%;",
            field::Root {
                field::Label { "Workspace Slug" }
                field::Control {
                    placeholder: "acme-corp",
                    "data-size": "sm",
                }
                field::Description { "Used in your public documentation URL." }
            }
            field::Root {
                invalid: true,
                field::Label { "API Endpoint" }
                field::Control {
                    input_type: "url",
                    placeholder: "https://api.example.com",
                    "data-size": "sm",
                }
                field::Error { "Must use HTTPS scheme." }
            }
        }
    }
}

pub fn render_fieldset(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem; width: 100%;",
            fieldset::Root {
                fieldset::Legend { "Notification Preferences" }
                p { style: "margin: 0 0 0.5rem; font-size: 0.75rem; color: var(--kit-fg-secondary);",
                    "Choose how deployment alerts reach your team."
                }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                    checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: "Email alerts",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Email alerts"
                }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; cursor: pointer;",
                    checkbox::Root { aria_label: "Weekly digest",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Weekly digest"
                }
            }
            fieldset::Root { disabled: true,
                fieldset::Legend { "Archived Channel (Disabled)" }
                label { style: "display: inline-flex; gap: 0.5rem; align-items: center; opacity: 0.6;",
                    checkbox::Root { disabled: true, aria_label: "Legacy webhook",
                        checkbox::Indicator { CheckboxGlyph { indeterminate: false } }
                    }
                    "Legacy webhook"
                }
            }
        }
    }
}
