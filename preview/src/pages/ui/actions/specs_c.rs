//! Static API specs for Actions & Form Controls (part 3: numeric & passcode inputs).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const NUMBER_FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "Number Field",
    description: "Compound numeric stepper with min/max/step clamping and accessible increment/decrement triggers.",
    badge: Some("5 parts"),
    styled_code: "use adoreka_kit::ui::number_field;\nrsx! { number_field::Root { default_value: 12.0, min: 0.0, max: 100.0, number_field::Group { number_field::Decrement { \"−\" } number_field::Input {} number_field::Increment { \"+\" } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled spinbutton.",
    anatomy: "number_field::Root { number_field::Group { Decrement {} Input {} Increment {} } }",
    parts: &[
        PartRow {
            name: "number_field::Root / Group",
            role: "div",
            desc: "Context and input container.",
        },
        PartRow {
            name: "number_field::Input / Increment / Decrement",
            role: "spinbutton/button",
            desc: "Editable value and stepper buttons.",
        },
    ],
    props: &[
        PropRow {
            name: "default_value",
            ty: "f64",
            default: "0.0",
            desc: "Initial numeric value.",
        },
        PropRow {
            name: "min / max / step",
            ty: "f64",
            default: "0 / 100 / 1",
            desc: "Bounds and increment delta.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "number-field | number-field-group | number-field-input | number-field-increment | number-field-decrement",
        target: "div/input/button",
        desc: "Stepper slots.",
    }],
    keys: &[KeyRow {
        key: "ArrowUp / ArrowDown",
        scope: "number-field-input",
        behavior: "Increments or decrements by step.",
    }],
    a11y_notes: "Exposes spinbutton semantics with clamped min/max values.",
};

pub const OTP_INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Actions & Forms · adoreka-headless",
    title: "OTP Input",
    description: "Segmented one-time passcode input supporting Numeric, Alphanumeric, and Alphabetic validation patterns.",
    badge: Some("3 modes"),
    styled_code: "use adoreka_kit::ui::otp_input;\nrsx! { otp_input::Root { length: 6, pattern: otp_input::OtpPattern::Numeric, /* Group + Slot */ } }",
    headless_code: "// Pure headless keyboard navigation and paste distribution.",
    anatomy: "otp_input::Root { otp_input::Group { Slot {} } otp_input::Separator {} otp_input::Group { Slot {} } }",
    parts: &[
        PartRow {
            name: "otp_input::Root / Group",
            role: "group",
            desc: "Coordinates slot focus and paste.",
        },
        PartRow {
            name: "otp_input::Slot / Separator",
            role: "textbox/span",
            desc: "Individual character slot and visual divider.",
        },
    ],
    props: &[
        PropRow { name: "length", ty: "usize", default: "6", desc: "Number of passcode slots." },
        PropRow {
            name: "pattern",
            ty: "OtpPattern",
            default: "Numeric",
            desc: "Allowed character class.",
        },
    ],
    variants_info: &[PropRow {
        name: "OtpPattern",
        ty: "enum",
        default: "Numeric",
        desc: "Numeric | Alphanumeric | Alphabetic",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "otp-input | otp-group | otp-slot | otp-separator",
        target: "div/input/span",
        desc: "OTP slots.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight / Backspace",
        scope: "otp-slot",
        behavior: "Moves across passcode slots.",
    }],
    a11y_notes: "Each slot carries descriptive accessible naming and keyboard navigation.",
};
