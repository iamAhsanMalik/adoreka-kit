//! Static API specs for Actions & Form Controls (part 1b: Field, Fieldset, `FormField`, Label).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Field",
    description: "Compound field primitive wiring label, control, description, and validation error IDs automatically.",
    badge: Some("5 parts"),
    styled_code: r#"use adoreka_kit::ui::field;
use dioxus::prelude::*;

#[component]
pub fn EndpointFields() -> Element {
    rsx! {
        field::Root {
            field::Label { "Workspace Slug" }
            field::Control { placeholder: "acme-corp", "data-size": "sm" }
            field::Description { "Used in your public documentation URL." }
        }
        field::Root {
            invalid: true,
            field::Label { "API Endpoint" }
            field::Control { input_type: "url", placeholder: "https://" }
            field::Error { "Must use HTTPS scheme." }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::field;
use dioxus::prelude::*;

#[component]
pub fn HeadlessField() -> Element {
    rsx! {
        field::Root {
            field::Label { "Workspace Slug" }
            field::Control { placeholder: "acme-corp" }
            field::Description { "Used in your public documentation URL." }
        }
    }
}"#,
    anatomy: "field::Root { field::Label {} field::Control {} field::Description {} field::Error {} }",
    parts: &[
        PartRow {
            name: "field::Root",
            role: "div",
            desc: "Shares generated control/help/error IDs.",
        },
        PartRow {
            name: "field::Label / Control / Description / Error",
            role: "label/div/p",
            desc: "Semantic field parts.",
        },
    ],
    props: &[PropRow {
        name: "invalid",
        ty: "bool",
        default: "false",
        desc: "Marks field invalid.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "field | field-label | field-control | field-description | field-error",
        target: "div/label/p",
        desc: "Field layout slots.",
    }],
    keys: &[],
    a11y_notes: "Automatically links aria-describedby and aria-invalid.",
};

pub const FIELDSET_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Fieldset",
    description: "Semantic <fieldset> + <legend> wrapper for grouping related form controls.",
    badge: Some("2 parts"),
    styled_code: r#"use adoreka_kit::ui::{checkbox, fieldset};
use dioxus::prelude::*;

#[component]
pub fn AlertsFieldset() -> Element {
    rsx! {
        fieldset::Root {
            fieldset::Legend { "Notification Preferences" }
            label { class: "inline-flex items-center gap-2",
                checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: "Email alerts",
                    checkbox::Indicator { "✓" }
                }
                "Email alerts"
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::{checkbox, fieldset};
use dioxus::prelude::*;

#[component]
pub fn HeadlessFieldset() -> Element {
    rsx! {
        fieldset::Root {
            fieldset::Legend { "Notification Preferences" }
            checkbox::Root { aria_label: "Email alerts", checkbox::Indicator { "✓" } }
        }
    }
}"#,
    anatomy: "fieldset::Root { fieldset::Legend {} /* controls */ }",
    parts: &[
        PartRow { name: "fieldset::Root", role: "group", desc: "Native <fieldset> container." },
        PartRow { name: "fieldset::Legend", role: "legend", desc: "Group accessible caption." },
    ],
    props: &[PropRow {
        name: "disabled",
        ty: "bool",
        default: "false",
        desc: "Disables descendant controls.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "fieldset | fieldset-legend",
        target: "fieldset/legend",
        desc: "Fieldset slots.",
    }],
    keys: &[],
    a11y_notes: "Screen readers announce the legend when focus enters the group.",
};

pub const FORM_FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "FormField",
    description: "Enterprise single-call form field wrapper supporting required indicator, hint text, validation error, and character counter.",
    badge: Some("Enterprise"),
    styled_code: r#"use adoreka_kit::ui::form_field::FormField;
use dioxus::prelude::*;

#[component]
pub fn ProjectNameField() -> Element {
    let mut name = use_signal(|| "Adoreka Kit".to_owned());
    rsx! {
        FormField {
            for_id: "ff-name",
            label: "Project Name",
            required: true,
            hint: "Visible in workspace switcher.",
            character_count: Some((name.read().chars().count(), Some(40))),
            input {
                id: "ff-name",
                r#type: "text",
                "data-slot": "input",
                value: "{name.read()}",
                oninput: move |evt| name.set(evt.value()),
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::form_field::FormField;
use dioxus::prelude::*;

#[component]
pub fn HeadlessFormField() -> Element {
    rsx! {
        FormField {
            for_id: "project-name",
            label: "Project Name",
            required: true,
            hint: "Visible in workspace switcher.",
            input { id: "project-name", r#type: "text" }
        }
    }
}"#,
    anatomy: "FormField { for_id, label, required, hint, error, character_count, children }",
    parts: &[PartRow {
        name: "FormField",
        role: "div",
        desc: "Renders label, required marker, control slot, hint/error, and count.",
    }],
    props: &[
        PropRow {
            name: "label",
            ty: "Option<String>",
            default: "None",
            desc: "Visible label text.",
        },
        PropRow {
            name: "required",
            ty: "bool",
            default: "false",
            desc: "Shows required indicator.",
        },
        PropRow {
            name: "hint / error / character_count",
            ty: "Option<String> / Option<(usize, Option<usize>)>",
            default: "None",
            desc: "Auxiliary messages and counter readout.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "form-field | form-field-label | form-field-required | form-field-control | form-field-hint | form-field-error | form-field-count",
        target: "div/label/p",
        desc: "FormField slots.",
    }],
    keys: &[],
    a11y_notes: "Links label html_for and renders accessible error text.",
};

pub const LABEL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Label",
    description: "Accessible native <label> primitive associating visible text with any control ID.",
    badge: Some("A11y"),
    styled_code: r#"use adoreka_kit::ui::label;
use dioxus::prelude::*;

#[component]
pub fn DisplayNameLabel() -> Element {
    rsx! {
        div { class: "flex flex-col gap-1.5",
            label::Root { html_for: "display-name", "Display Name *" }
            input { id: "display-name", r#type: "text", "data-slot": "input", placeholder: "Ada Lovelace" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::label;
use dioxus::prelude::*;

#[component]
pub fn HeadlessLabel() -> Element {
    rsx! {
        label::Root { html_for: "display-name", "Display Name" }
        input { id: "display-name", r#type: "text" }
    }
}"#,
    anatomy: "label::Root { html_for, children }",
    parts: &[PartRow { name: "label::Root", role: "label", desc: "Native <label> element." }],
    props: &[PropRow {
        name: "html_for",
        ty: "Option<String>",
        default: "None",
        desc: "Target control ID.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "label",
        target: "label",
        desc: "Label styling slot.",
    }],
    keys: &[],
    a11y_notes: "Clicking the label focuses the target control natively.",
};
