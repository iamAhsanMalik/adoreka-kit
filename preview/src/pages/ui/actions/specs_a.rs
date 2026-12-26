//! Static API specs for Actions & Form Controls (part 1: first 7 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const CHECKBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Checkbox",
    description: "Tri-state WAI-ARIA checkbox supporting Unchecked, Checked, Indeterminate, and Disabled states.",
    badge: Some("3 states"),
    styled_code: "use adoreka_kit::ui::checkbox;\nrsx! { checkbox::Root { default_checked: checkbox::CheckboxState::Checked, aria_label: \"Accept\", checkbox::Indicator { \"✓\" } } }",
    headless_code: "// Omit AdorekaStyles for unstyled WAI-ARIA checkbox.",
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
    styled_code: "use adoreka_kit::ui::choice_cards::*;\nrsx! { ChoiceCards { options, value, columns: 3, on_change } }",
    headless_code: "// Same API without AdorekaStyles.",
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
    styled_code: "use adoreka_kit::ui::copy_button::CopyButton;\nrsx! { CopyButton { text: \"cargo add adoreka-kit\", label: \"Copy\" } }",
    headless_code: "// Works identically with zero CSS.",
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

pub const FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Field",
    description: "Compound field primitive wiring label, control, description, and validation error IDs automatically.",
    badge: Some("5 parts"),
    styled_code: "use adoreka_kit::ui::field;\nrsx! { field::Root { field::Label { \"Slug\" } field::Control { placeholder: \"acme\" } field::Description { \"Help\" } } }",
    headless_code: "// Omit AdorekaStyles for raw semantics.",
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
    styled_code: "use adoreka_kit::ui::fieldset;\nrsx! { fieldset::Root { fieldset::Legend { \"Alerts\" } /* controls */ } }",
    headless_code: "// Pure native HTML fieldset/legend.",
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
    styled_code: "use adoreka_kit::ui::form_field::FormField;\nrsx! { FormField { for_id: \"x\", label: \"Name\", required: true, hint: \"Help\", character_count: Some((11, Some(40))), input {} } }",
    headless_code: "// Unstyled structural wrapper without AdorekaStyles.",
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
    styled_code: "use adoreka_kit::ui::label;\nrsx! { label::Root { html_for: \"email\", \"Email\" } }",
    headless_code: "// Zero CSS required.",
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
