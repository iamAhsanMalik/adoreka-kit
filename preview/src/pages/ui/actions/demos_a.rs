//! Live variant demos for Actions & Form Controls (part 1: first 9 primitives).

use adoreka_kit::ui::{
    checkbox, choice_cards, copy_button, field, fieldset, form_field, label, number_field,
    otp_input,
};
use dioxus::prelude::*;

pub fn render_checkbox(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 1rem; align-items: center;",
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { default_checked: checkbox::CheckboxState::Unchecked, aria_label: "Unchecked", checkbox::Indicator {} }
                "Unchecked"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: "Checked", checkbox::Indicator { "✓" } }
                "Checked"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { default_checked: checkbox::CheckboxState::Indeterminate, aria_label: "Indeterminate", checkbox::Indicator { "–" } }
                "Indeterminate"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { disabled: true, default_checked: checkbox::CheckboxState::Checked, aria_label: "Disabled", checkbox::Indicator { "✓" } }
                "Disabled"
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
    let mut status = use_signal(|| "Ready".to_owned());
    rsx! {
        div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;",
            copy_button::CopyButton {
                text: "cargo add adoreka-kit --no-default-features --features ui-full",
                label: "Copy install cmd",
                copied_label: "Copied!",
                on_copied: move |_| status.set("Copied install command".to_owned()),
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{status.read()}" }
        }
    }
}

pub fn render_field(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1rem;",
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
                    placeholder: "https://",
                    "data-size": "sm",
                    "data-invalid": "true",
                }
                field::Error { "Must use HTTPS scheme." }
            }
        }
    }
}

pub fn render_fieldset(_s: bool) -> Element {
    rsx! {
        fieldset::Root {
            fieldset::Legend { "Notification Preferences" }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: "Email alerts", checkbox::Indicator { "✓" } }
                "Email alerts"
            }
            label { style: "display: inline-flex; gap: 0.5rem; align-items: center;",
                checkbox::Root { aria_label: "Weekly digest", checkbox::Indicator {} }
                "Weekly digest"
            }
        }
    }
}

pub fn render_form_field(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.875rem; max-width: 24rem;",
            form_field::FormField {
                for_id: "ff-name",
                label: "Project Name",
                required: true,
                hint: "Visible in workspace switcher.",
                character_count: Some((11, Some(40))),
                input { id: "ff-name", r#type: "text", "data-slot": "input", "data-size": "sm", value: "Adoreka Kit" }
            }
            form_field::FormField {
                for_id: "ff-domain",
                label: "Custom Domain",
                error: "Domain is already claimed by another team.",
                input { id: "ff-domain", r#type: "text", "data-slot": "input", "data-size": "sm", "data-invalid": "true", value: "docs.example.com" }
            }
        }
    }
}

pub fn render_label(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.375rem; max-width: 20rem;",
            label::Root { html_for: "lbl-demo-input", "Display Name" }
            input { id: "lbl-demo-input", r#type: "text", "data-slot": "input", "data-size": "sm", placeholder: "Click the label above to focus" }
        }
    }
}

pub fn render_number_field(_s: bool) -> Element {
    rsx! {
        number_field::Root { default_value: 12.0, min: 0.0, max: 100.0, step: 2.0,
            number_field::Group {
                number_field::Decrement { "−" }
                number_field::Input { aria_label: "Quantity" }
                number_field::Increment { "+" }
            }
        }
    }
}

pub fn render_otp_input(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.875rem;",
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Numeric (6 digits with separator)" }
                otp_input::Root { length: 6, pattern: otp_input::OtpPattern::Numeric,
                    otp_input::Group {
                        otp_input::Slot { index: 0 }
                        otp_input::Slot { index: 1 }
                        otp_input::Slot { index: 2 }
                    }
                    otp_input::Separator { "—" }
                    otp_input::Group {
                        otp_input::Slot { index: 3 }
                        otp_input::Slot { index: 4 }
                        otp_input::Slot { index: 5 }
                    }
                }
            }
            div {
                span { style: "display: block; font-size: 0.75rem; color: var(--kit-fg-secondary); margin-bottom: 0.25rem;", "Alphanumeric (4 chars)" }
                otp_input::Root { length: 4, pattern: otp_input::OtpPattern::Alphanumeric,
                    otp_input::Group {
                        otp_input::Slot { index: 0 }
                        otp_input::Slot { index: 1 }
                        otp_input::Slot { index: 2 }
                        otp_input::Slot { index: 3 }
                    }
                }
            }
        }
    }
}
