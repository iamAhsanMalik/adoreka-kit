//! Static API specs for Media & Workspace (part 2: primitives 5–9).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const EDITOR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Editor",
    description: "Structured code/text editor shell combining toolbar, optional line-number gutter, accessible textarea input, and status bar.",
    badge: Some("Input"),
    styled_code: r#"use adoreka_kit::ui::editor;
use dioxus::prelude::*;

#[component]
pub fn CodeEditor() -> Element {
    rsx! {
        editor::Root { default_value: "fn main() {\n    println!(\"Adoreka\");\n}".to_owned(),
            editor::Toolbar { "main.rs · Rust 2024" }
            editor::Body {
                editor::Gutter { "1\n2\n3" }
                editor::Input { aria_label: "Rust source code".to_owned() }
            }
            editor::Status { "Ln 1, Col 1" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::editor;
use dioxus::prelude::*;

#[component]
pub fn HeadlessEditor() -> Element {
    rsx! {
        editor::Root { default_value: "// code".to_owned(),
            editor::Body { editor::Input { aria_label: "Code".to_owned() } }
        }
    }
}"#,
    anatomy: "Root { Toolbar {} Body { Gutter {} Input { aria_label } } Status {} }",
    parts: &[
        PartRow { name: "editor::Input", role: "textbox", desc: "Multi-line text input." },
        PartRow {
            name: "Toolbar / Gutter / Status",
            role: "div",
            desc: "Supporting editor chrome slots.",
        },
    ],
    props: &[
        PropRow {
            name: "value / default_value",
            ty: "String",
            default: "\"\"",
            desc: "Controlled or initial text.",
        },
        PropRow { name: "read_only", ty: "bool", default: "false", desc: "Prevents edits." },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "editor-*",
        target: "slots",
        desc: "Layout styling hooks.",
    }],
    keys: &[],
    a11y_notes: "editor::Input requires an explicit aria_label.",
};

pub const IMAGE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Image",
    description: "Image container managing Loading, Loaded, and Error lifecycle states with dedicated loading and fallback slots.",
    badge: Some("States"),
    styled_code: r#"use adoreka_kit::ui::image;
use dioxus::prelude::*;

#[component]
pub fn ResponsiveBanner() -> Element {
    rsx! {
        image::Root {
            image::Img { src: "/assets/banner.webp".to_owned(), alt: "Workspace banner".to_owned() }
            image::Loading { "Loading image…" }
            image::Fallback { "Image unavailable" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::image;
use dioxus::prelude::*;

#[component]
pub fn HeadlessImage() -> Element {
    rsx! {
        image::Root {
            image::Img { src: "/assets/banner.webp".to_owned(), alt: "Banner".to_owned() }
            image::Fallback { "Missing" }
        }
    }
}"#,
    anatomy: "image::Root { Img { src, alt } Loading {} Fallback {} }",
    parts: &[
        PartRow { name: "image::Img", role: "img", desc: "Native image with required alt text." },
        PartRow { name: "Loading / Fallback", role: "span", desc: "Conditional status slots." },
    ],
    props: &[PropRow {
        name: "src / alt",
        ty: "String",
        default: "required",
        desc: "Source URL and WCAG 1.1.1 alt text.",
    }],
    variants_info: &[PropRow {
        name: "ImageStatus",
        ty: "enum",
        default: "Loading",
        desc: "Loading | Loaded | Error",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-status",
        values: "loading | loaded | error",
        target: "image",
        desc: "Current load lifecycle token.",
    }],
    keys: &[],
    a11y_notes: "Requires explicit alt text on image::Img (pass \"\" only when decorative).",
};
