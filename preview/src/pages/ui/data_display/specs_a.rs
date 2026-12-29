//! Static API specs for Data Display (part 1: first 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::DataAttrRow;
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const AVATAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Avatar",
    description: "Accessible user avatar container tracking image loading state (loading, loaded, error) and gracefully revealing initials fallback.",
    badge: Some("Fallback"),
    styled_code: r#"use adoreka_kit::ui::avatar;
use dioxus::prelude::*;

#[component]
pub fn UserAvatar() -> Element {
    rsx! {
        avatar::Root {
            avatar::Image { src: "/assets/avatar.png".to_owned(), alt: "Amina Malik".to_owned() }
            avatar::Fallback { "AM" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::avatar;
use dioxus::prelude::*;

#[component]
pub fn HeadlessAvatar() -> Element {
    rsx! { avatar::Root { avatar::Fallback { "AK" } } }
}"#,
    anatomy: "avatar::Root { avatar::Image { src, alt } avatar::Fallback {} }",
    parts: &[
        PartRow {
            name: "avatar::Root",
            role: "span",
            desc: "State coordinator for image/fallback.",
        },
        PartRow {
            name: "avatar::Image",
            role: "img",
            desc: "Avatar image with required alt text.",
        },
        PartRow { name: "avatar::Fallback", role: "span", desc: "Initials/icon fallback." },
    ],
    props: &[
        PropRow {
            name: "src",
            ty: "ReadSignal<String>",
            default: "required",
            desc: "Image source URL or data URI.",
        },
        PropRow {
            name: "alt",
            ty: "ReadSignal<String>",
            default: "required",
            desc: "WCAG 1.1.1 alt text.",
        },
    ],
    variants_info: &[PropRow {
        name: "AvatarState",
        ty: "enum",
        default: "Loading",
        desc: "Loading | Loaded | Error",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-state",
        values: "loading | loaded | error",
        target: "avatar",
        desc: "Current image load state.",
    }],
    keys: &[],
    a11y_notes: "Requires explicit alt text on avatar::Image (use \"\" only for decorative images).",
};

pub const CODE_BLOCK_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Code Block",
    description: "Monospace code snippet block supporting optional title header, language badge, line numbers, and copy-to-clipboard button.",
    badge: Some("Copy"),
    styled_code: r#"use adoreka_kit::ui::code_block::CodeBlock;
use dioxus::prelude::*;

#[component]
pub fn RustSnippet() -> Element {
    rsx! {
        CodeBlock {
            title: Some("main.rs".to_owned()),
            code: "fn main() { println!(\"Adoreka\"); }".to_owned(),
            language: Some("rust".to_owned()),
            show_line_numbers: true,
            copyable: true,
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::code_block::CodeBlock;
use dioxus::prelude::*;

#[component]
pub fn HeadlessCodeBlock() -> Element {
    rsx! { CodeBlock { code: "cargo add adoreka-kit".to_owned(), language: Some("shell".to_owned()) } }
}"#,
    anatomy: "CodeBlock { code, language?, title?, show_line_numbers, copyable, on_copy? }",
    parts: &[PartRow {
        name: "CodeBlock",
        role: "region",
        desc: "Header bar, copy button, and <pre><code> body.",
    }],
    props: &[
        PropRow { name: "code", ty: "String", default: "required", desc: "Raw source text." },
        PropRow {
            name: "show_line_numbers",
            ty: "bool",
            default: "false",
            desc: "Prepends numeric gutter.",
        },
        PropRow {
            name: "copyable",
            ty: "bool",
            default: "false",
            desc: "Renders copy action button.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "code-block",
        target: "root",
        desc: "Styling hook for container.",
    }],
    keys: &[],
    a11y_notes: "Copy control uses a native <button> with descriptive aria-label.",
};

pub const DESCRIPTION_LIST_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Data Display · adoreka-headless",
    title: "Description List",
    description: "Semantic key-value metadata layout rendering native HTML <dl>, <dt>, and <dd> elements.",
    badge: Some("DL"),
    styled_code: r#"use adoreka_kit::ui::description_list;
use dioxus::prelude::*;

#[component]
pub fn StackDetails() -> Element {
    rsx! {
        description_list::Root {
            description_list::Item {
                description_list::Term { "Framework" }
                description_list::Details { "Dioxus 0.8" }
            }
            description_list::Item {
                description_list::Term { "Architecture" }
                description_list::Details { "Pure Headless" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::description_list;
use dioxus::prelude::*;

#[component]
pub fn HeadlessDescriptionList() -> Element {
    rsx! {
        description_list::Root {
            description_list::Item {
                description_list::Term { "Key" }
                description_list::Details { "Value" }
            }
        }
    }
}"#,
    anatomy: "description_list::Root { Item { Term {} Details {} } }",
    parts: &[
        PartRow { name: "Root", role: "dl", desc: "Definition list container." },
        PartRow { name: "Item", role: "div", desc: "Term/details grouping wrapper." },
        PartRow { name: "Term / Details", role: "dt / dd", desc: "Label and value elements." },
    ],
    props: &[],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "description-list-*",
        target: "slots",
        desc: "Slot selectors.",
    }],
    keys: &[],
    a11y_notes: "Uses native HTML definition list semantics for screen readers.",
};
