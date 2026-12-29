//! Static API specs for Actions & Form Controls (part 1: first 7 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const CHECKBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Checkbox",
    description: "Tri-state WAI-ARIA checkbox supporting Unchecked, Checked, Indeterminate, and Disabled states.",
    badge: Some("3 states"),
    styled_code: r#"use adoreka_kit::ui::checkbox::{self, CheckboxState};
use dioxus::prelude::*;

#[component]
pub fn TermsCheckbox() -> Element {
    let mut state = use_signal(|| CheckboxState::Checked);
    rsx! {
        label { class: "inline-flex items-center gap-2 cursor-pointer",
            checkbox::Root {
                class: "h-4 w-4 rounded border border-zinc-300 data-[state=checked]:bg-zinc-900 data-[state=checked]:text-white flex items-center justify-center",
                checked: Some(*state.read()),
                aria_label: "Accept terms",
                on_checked_change: move |next| state.set(next),
                checkbox::Indicator {
                    svg {
                        width: "12", height: "12", view_box: "0 0 16 16", fill: "none",
                        stroke: "currentColor", stroke_width: "2.2",
                        polyline { points: "3.5 8.5 6.5 11.5 12.5 4.5" }
                    }
                }
            }
            "Accept terms and conditions"
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::checkbox::{self, CheckboxState};
use dioxus::prelude::*;

#[component]
pub fn HeadlessCheckbox() -> Element {
    let mut state = use_signal(|| CheckboxState::Unchecked);
    rsx! {
        label {
            checkbox::Root {
                checked: Some(*state.read()),
                aria_label: "Accept terms",
                on_checked_change: move |next| state.set(next),
                checkbox::Indicator { "Checked" }
            }
            "Accept terms"
        }
    }
}"#,
    anatomy: "checkbox::Root { checkbox::Indicator {} }",
    parts: &[
        PartRow {
            name: "checkbox::Root",
            role: "checkbox",
            desc: "Interactive button managing checked/indeterminate state.",
        },
        PartRow {
            name: "checkbox::Indicator",
            role: "span",
            desc: "Rendered only when checked or indeterminate.",
        },
    ],
    props: &[
        PropRow {
            name: "default_checked",
            ty: "CheckboxState",
            default: "Unchecked",
            desc: "Initial uncontrolled state.",
        },
        PropRow { name: "disabled", ty: "bool", default: "false", desc: "Prevents toggling." },
    ],
    variants_info: &[PropRow {
        name: "CheckboxState",
        ty: "enum",
        default: "Unchecked",
        desc: "Unchecked | Checked | Indeterminate",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "unchecked | checked | indeterminate",
        target: "button",
        desc: "Active checkbox state.",
    }],
    keys: &[KeyRow { key: "Space / Enter", scope: "checkbox", behavior: "Toggles checked state." }],
    a11y_notes: "Emits role=\"checkbox\" and aria-checked=\"true|false|mixed\".",
};

pub const CHOICE_CARDS_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Choice Cards",
    description: "Accessible radio card grid with title, description, optional badge, and roving Arrow-key navigation.",
    badge: Some("Roving"),
    styled_code: r#"use adoreka_kit::ui::choice_cards::{ChoiceCardOption, ChoiceCards};
use dioxus::prelude::*;

#[component]
pub fn PlanPicker() -> Element {
    let mut plan = use_signal(|| "pro".to_owned());
    let options = vec![
        ChoiceCardOption::new("hobby", "Hobby").description("Free forever for side projects"),
        ChoiceCardOption::new("pro", "Pro").description("Priority support & analytics").badge("Popular"),
        ChoiceCardOption::new("enterprise", "Enterprise").description("SSO, audit logs, SLA").badge("Custom"),
    ];
    rsx! {
        ChoiceCards {
            class: "grid gap-3",
            options,
            value: plan.read().clone(),
            columns: 3,
            on_change: move |next: String| plan.set(next),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::choice_cards::{ChoiceCardOption, ChoiceCards};
use dioxus::prelude::*;

#[component]
pub fn HeadlessChoiceCards() -> Element {
    let mut plan = use_signal(|| "pro".to_owned());
    let options = vec![
        ChoiceCardOption::new("hobby", "Hobby").description("Free tier"),
        ChoiceCardOption::new("pro", "Pro").description("Team tier").badge("Popular"),
    ];
    rsx! {
        ChoiceCards { options, value: plan.read().clone(), columns: 2, on_change: move |v| plan.set(v) }
    }
}"#,
    anatomy: "ChoiceCards { options: Vec<ChoiceCardOption>, value, columns, on_change }",
    parts: &[PartRow {
        name: "ChoiceCards",
        role: "radiogroup",
        desc: "Grid of role=\"radio\" selectable option cards.",
    }],
    props: &[
        PropRow {
            name: "options",
            ty: "Vec<ChoiceCardOption>",
            default: "required",
            desc: "Selectable card definitions.",
        },
        PropRow {
            name: "value",
            ty: "String",
            default: "required",
            desc: "Selected option value.",
        },
        PropRow { name: "columns", ty: "u8", default: "2", desc: "Preferred column count." },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "choice-cards | choice-card | choice-card-title | choice-card-description | choice-card-badge",
        target: "div/button",
        desc: "Card layout slots.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight",
        scope: "choice-card",
        behavior: "Moves focus and selection between cards.",
    }],
    a11y_notes: "Roving tabindex with aria-checked across all cards.",
};

pub const COPY_BUTTON_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Copy Button",
    description: "Zero-eval clipboard copy button backed by typed wasm32 web_sys::Clipboard API.",
    badge: Some("Web API"),
    styled_code: r#"use adoreka_kit::ui::copy_button::CopyButton;
use dioxus::prelude::*;

#[component]
pub fn InstallCommand() -> Element {
    let mut status = use_signal(|| "Ready".to_owned());
    let cmd = "cargo add adoreka-kit --no-default-features --features ui-full";
    rsx! {
        div { class: "ak-copy-bar",
            code { "{cmd}" }
            CopyButton {
                text: cmd,
                label: "Copy",
                copied_label: "Copied ✓",
                on_copied: move |_| status.set("Copied!".to_owned()),
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::copy_button::CopyButton;
use dioxus::prelude::*;

#[component]
pub fn HeadlessCopyButton() -> Element {
    rsx! {
        CopyButton {
            text: "cargo add adoreka-kit --no-default-features --features ui-full",
            label: "Copy",
            copied_label: "Copied!",
        }
    }
}"#,
    anatomy: "CopyButton { text, label, copied_label, on_copied }",
    parts: &[PartRow {
        name: "CopyButton",
        role: "button",
        desc: "Writes text to clipboard and announces confirmation.",
    }],
    props: &[
        PropRow {
            name: "text",
            ty: "String",
            default: "required",
            desc: "Payload written to clipboard.",
        },
        PropRow { name: "label", ty: "Option<String>", default: "\"Copy\"", desc: "Idle label." },
        PropRow {
            name: "copied_label",
            ty: "Option<String>",
            default: "\"Copied\"",
            desc: "Feedback label.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "copy-button",
        target: "button",
        desc: "Copy button slot.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "copy-button",
        behavior: "Copies text to clipboard.",
    }],
    a11y_notes: "Uses typed web_sys::Clipboard on wasm32 (zero document::eval).",
};
