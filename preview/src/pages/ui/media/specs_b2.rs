//! Static API specs for Media & Workspace (part 2b: Message, `MessageScroller`, `PdfViewer`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const MESSAGE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Message",
    description: "Semantic <article> conversation message supporting 3 roles (User, Assistant, System), 4 delivery statuses, header, timestamp, and action bar.",
    badge: Some("3 roles"),
    styled_code: r#"use adoreka_kit::ui::message::{self, MessageRole, MessageStatus};
use dioxus::prelude::*;

#[component]
pub fn AssistantMessage() -> Element {
    rsx! {
        message::Root { role_kind: MessageRole::Assistant, status: MessageStatus::Delivered,
            message::Header { message::Author { "Adoreka Bot" } message::Timestamp { "Just now" } }
            message::Content { "All checks passed." }
            message::Actions { message::Action { "Copy" } message::Action { "Reply" } }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::message::{self, MessageRole, MessageStatus};
use dioxus::prelude::*;

#[component]
pub fn HeadlessMessage() -> Element {
    rsx! { message::Root { role_kind: MessageRole::Assistant, status: MessageStatus::Delivered, message::Content { "Done" } } }
}"#,
    anatomy: "Root { role_kind, status, Header { Author {} Timestamp {} } Content {} Actions { Action {} } }",
    parts: &[
        PartRow { name: "message::Root", role: "article", desc: "Semantic message card." },
        PartRow { name: "message::Timestamp", role: "time", desc: "ISO datetime metadata." },
    ],
    props: &[
        PropRow {
            name: "role_kind",
            ty: "MessageRole",
            default: "User",
            desc: "Author classification.",
        },
        PropRow {
            name: "status",
            ty: "MessageStatus",
            default: "Sent",
            desc: "Delivery lifecycle state.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "MessageRole",
            ty: "enum",
            default: "User",
            desc: "User | Assistant | System",
        },
        PropRow {
            name: "MessageStatus",
            ty: "enum",
            default: "Sent",
            desc: "Sending | Sent | Delivered | Error",
        },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-role",
            values: "user | assistant | system",
            target: "message",
            desc: "Role styling hook.",
        },
        DataAttrRow {
            attr: "data-status",
            values: "sending | sent | delivered | error",
            target: "message",
            desc: "Status indicator hook.",
        },
    ],
    keys: &[],
    a11y_notes: "Uses native <article>, <header>, and <time> landmarks.",
};

pub const MESSAGE_SCROLLER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Message Scroller",
    description: "Scrollable message feed viewport paired with an accessible Jump-to-Bottom trigger button.",
    badge: Some("Chat"),
    styled_code: r#"use adoreka_kit::ui::message_scroller as ms;
use dioxus::prelude::*;

#[component]
pub fn ChatScroller() -> Element {
    rsx! {
        ms::Root {
            ms::Viewport {
                ms::List { aria_label: "Chat transcript".to_owned(),
                    for i in 1..=8 { div { key: "{i}", "Message #{i}" } }
                }
            }
            ms::JumpToBottom { aria_label: "Jump to latest message", "Latest ↓" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::message_scroller as ms;
use dioxus::prelude::*;

#[component]
pub fn HeadlessMessageScroller() -> Element {
    rsx! {
        ms::Root {
            ms::Viewport { ms::List { aria_label: "Chat".to_owned(), div { "Message #1" } } }
            ms::JumpToBottom { "Latest" }
        }
    }
}"#,
    anatomy: "Root { Viewport { List { aria_label } } JumpToBottom { aria_label } }",
    parts: &[
        PartRow { name: "Viewport", role: "div", desc: "Scrollable conversation region." },
        PartRow { name: "JumpToBottom", role: "button", desc: "Scrolls back to newest messages." },
    ],
    props: &[PropRow {
        name: "default_at_bottom",
        ty: "bool",
        default: "true",
        desc: "Initial bottom pin state.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "message-scroller-*",
        target: "slots",
        desc: "Layout styling hooks.",
    }],
    keys: &[KeyRow {
        key: "PageUp / PageDown",
        scope: "Viewport",
        behavior: "Scrolls focusable viewport.",
    }],
    a11y_notes: "Add tabindex=\"0\" on scrollable viewports so keyboard users can scroll.",
};

pub const PDF_VIEWER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "PDF Viewer",
    description: "Pure-Rust PDF viewer state & toolbar primitives supporting page navigation, zoom (25%–400%), 90° rotation, thumbnail sidebar toggle, fit modes, and view modes.",
    badge: Some("Docs"),
    styled_code: r#"use adoreka_kit::ui::pdf_viewer::{self, PdfFitMode, PdfViewMode};
use dioxus::prelude::*;

#[component]
pub fn SpecPdfViewer() -> Element {
    rsx! {
        pdf_viewer::Root { total_pages: 6, fit_mode: PdfFitMode::Width, view_mode: PdfViewMode::Single,
            pdf_viewer::Toolbar {
                pdf_viewer::PrevPageTrigger { "Prev" }
                pdf_viewer::NextPageTrigger { "Next" }
                pdf_viewer::ZoomOutTrigger { "−" }
                pdf_viewer::ZoomInTrigger { "+" }
            }
            pdf_viewer::Viewport { "Page preview canvas" }
        }
    }
}"#,
    headless_code: r"use adoreka_kit::ui::pdf_viewer::{self, PdfFitMode, PdfViewMode};
use dioxus::prelude::*;

#[component]
pub fn HeadlessPdfViewer() -> Element {
    rsx! { pdf_viewer::Root { total_pages: 6, fit_mode: PdfFitMode::Width, view_mode: PdfViewMode::Single, pdf_viewer::Viewport {} } }
}",
    anatomy: "Root { SidebarToggle {} PrevPageTrigger {} NextPageTrigger {} ZoomOutTrigger {} ZoomInTrigger {} RotateTrigger {} Viewport {} }",
    parts: &[
        PartRow { name: "pdf_viewer::Root", role: "region", desc: "Provides PdfViewerContext." },
        PartRow {
            name: "pdf_viewer::Viewport",
            role: "div",
            desc: "Exposes data-page, data-zoom, data-rotation.",
        },
    ],
    props: &[
        PropRow { name: "total_pages", ty: "usize", default: "1", desc: "Total page count." },
        PropRow {
            name: "src",
            ty: "Option<String>",
            default: "None",
            desc: "Validated http(s)/blob/relative URL.",
        },
    ],
    variants_info: &[
        PropRow { name: "PdfFitMode", ty: "enum", default: "Width", desc: "Width | Page | Actual" },
        PropRow { name: "PdfViewMode", ty: "enum", default: "Single", desc: "Single | Continuous" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-fit-mode",
            values: "width | page | actual",
            target: "pdf-viewer",
            desc: "Scaling policy.",
        },
        DataAttrRow {
            attr: "data-view-mode",
            values: "single | continuous",
            target: "pdf-viewer",
            desc: "Scroll layout.",
        },
    ],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "Toolbar",
        behavior: "Activates toolbar controls.",
    }],
    a11y_notes: "Sanitizes URLs to block javascript: URIs and labels every toolbar button explicitly.",
};
