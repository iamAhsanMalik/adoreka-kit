//! Static API specs for Media & Workspace (part 3: remaining 4 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const QR_CODE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "QR Code",
    description: "Pure-Rust SVG QR matrix generator with 4 error-correction levels, 3 module shapes (Square, Rounded, Dots), 4 status overlays, TOTP timer, secret key, and Code128 barcode.",
    badge: Some("SVG"),
    styled_code: r#"use adoreka_kit::ui::qr_code::{self, QrErrorCorrection, QrShape};
use dioxus::prelude::*;

#[component]
pub fn AuthQrCode() -> Element {
    rsx! {
        qr_code::Root { value: "https://adoreka.dev".to_owned(), level: QrErrorCorrection::Medium, shape: QrShape::Dots,
            qr_code::Frame {}
            qr_code::Caption { "Scan to pair device" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::qr_code::{self, QrErrorCorrection, QrShape};
use dioxus::prelude::*;

#[component]
pub fn HeadlessQrCode() -> Element {
    rsx! { qr_code::Root { value: "https://adoreka.dev".to_owned(), level: QrErrorCorrection::Medium, shape: QrShape::Square, qr_code::Frame {} } }
}"#,
    anatomy: "Root { value, level, shape, status, Frame { StatusOverlay {} } Caption {} Timer {} SecretKey {} Barcode {} Actions {} }",
    parts: &[
        PartRow { name: "qr_code::Frame", role: "img", desc: "Pure RSX SVG QR matrix." },
        PartRow { name: "qr_code::Barcode", role: "img", desc: "Pure RSX SVG Code128 strip." },
        PartRow { name: "qr_code::Timer", role: "timer", desc: "Countdown bar or ring indicator." },
    ],
    props: &[
        PropRow {
            name: "value",
            ty: "String",
            default: "required",
            desc: "Encoded QR payload text.",
        },
        PropRow {
            name: "remaining_secs",
            ty: "u32",
            default: "required",
            desc: "Seconds remaining on Timer.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "QrErrorCorrection",
            ty: "enum",
            default: "Medium",
            desc: "Low | Medium | Quartile | High",
        },
        PropRow { name: "QrShape", ty: "enum", default: "Square", desc: "Square | Rounded | Dots" },
        PropRow {
            name: "QrStatus",
            ty: "enum",
            default: "Active",
            desc: "Active | Loading | Expired | Scanned",
        },
        PropRow { name: "QrTimerStyle", ty: "enum", default: "Bar", desc: "Bar | Ring" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-shape",
            values: "square | rounded | dots",
            target: "qr-code",
            desc: "Module corner radius.",
        },
        DataAttrRow {
            attr: "data-status",
            values: "active | loading | expired | scanned",
            target: "qr-code",
            desc: "Lifecycle status.",
        },
    ],
    keys: &[],
    a11y_notes: "SVG frames emit role=\"img\" with descriptive aria-label; status overlays use role=\"status\".",
};

pub const QUESTIONNAIRE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Questionnaire",
    description: "Multi-step survey <form> supporting controlled steps, single- and multi-choice questions, progress indicator, and Back/Next/Submit navigation.",
    badge: Some("Steps"),
    styled_code: r#"use adoreka_kit::ui::questionnaire as q;
use dioxus::prelude::*;

#[component]
pub fn OnboardingQuestionnaire() -> Element {
    rsx! {
        q::Root { total_steps: 2,
            q::Header { q::Title { "Workspace Setup" } q::Progress {} }
            q::Step { index: 0,
                q::Question {
                    q::Option { value: "web".to_owned(), "WebAssembly" }
                    q::Option { value: "native".to_owned(), "Dioxus Native (Blitz)" }
                }
            }
            q::Navigation { q::Prev { "Back" } q::Next { "Next" } q::Submit { "Finish" } }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::questionnaire as q;
use dioxus::prelude::*;

#[component]
pub fn HeadlessQuestionnaire() -> Element {
    rsx! { q::Root { total_steps: 2, q::Step { index: 0, q::Question { q::Option { value: "a".to_owned(), "A" } } } } }
}"#,
    anatomy: "Root { Header { Title {} Description {} Progress {} } Step { index, Question { Option {} } } Navigation { Prev {} Next {} Submit {} } }",
    parts: &[
        PartRow { name: "questionnaire::Root", role: "form", desc: "Step state coordinator." },
        PartRow {
            name: "questionnaire::Progress",
            role: "progressbar",
            desc: "Current step progress indicator.",
        },
    ],
    props: &[
        PropRow { name: "total_steps", ty: "usize", default: "1", desc: "Total survey steps." },
        PropRow {
            name: "multiple",
            ty: "bool",
            default: "false",
            desc: "Enables multi-select question mode.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "questionnaire-*",
        target: "slots",
        desc: "Form layout hooks.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Option",
        behavior: "Selects option or submits current step.",
    }],
    a11y_notes: "Pass aria_label via GlobalAttributes on questionnaire::Progress.",
};
