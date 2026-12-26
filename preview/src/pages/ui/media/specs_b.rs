//! Static API specs for Media & Workspace (part 2: primitives 5–9).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const EDITOR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Editor",
    description: "Structured code/text editor shell combining toolbar, optional line-number gutter, accessible textarea input, and status bar.",
    badge: Some("Input"),
    styled_code: "use adoreka_kit::ui::editor;\nrsx! { editor::Root { default_value: \"// code\".into(), editor::Body { editor::Gutter { \"1\" } editor::Input { aria_label: \"Code\".into() } } } }",
    headless_code: "// Controlled or uncontrolled value with read_only support.",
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
    description: "Image container managing `Loading`, `Loaded`, and `Error` lifecycle states with dedicated loading and fallback slots.",
    badge: Some("States"),
    styled_code: "use adoreka_kit::ui::image;\nrsx! { image::Root { image::Img { src: url, alt: \"Banner\".into() } image::Loading { \"Loading…\" } image::Fallback { \"Missing\" } } }",
    headless_code: "// Zero network fallback assumptions; works with data URIs.",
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

pub const MESSAGE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Media & Workspace · adoreka-headless",
    title: "Message",
    description: "Semantic `<article>` conversation message supporting 3 roles (`User`, `Assistant`, `System`), 4 delivery statuses, header, timestamp, and action bar.",
    badge: Some("3 roles"),
    styled_code: "use adoreka_kit::ui::message::{self, MessageRole, MessageStatus};\nrsx! { message::Root { role_kind: MessageRole::Assistant, status: MessageStatus::Delivered, message::Content { \"Done\" } } }",
    headless_code: "// Renders semantic <article>, <header>, and <time>.",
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
    styled_code: "use adoreka_kit::ui::message_scroller as ms;\nrsx! { ms::Root { ms::Viewport { ms::List { aria_label: \"Chat\".into(), /* items */ } } ms::JumpToBottom { \"Latest\" } } }",
    headless_code: "// Tracks scroll-at-bottom state cleanly.",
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
    styled_code: "use adoreka_kit::ui::pdf_viewer::{self, PdfFitMode, PdfViewMode};\nrsx! { pdf_viewer::Root { total_pages: 12, fit_mode: PdfFitMode::Width, view_mode: PdfViewMode::Single, pdf_viewer::Viewport {} } }",
    headless_code: "// Zero document::eval; URLs sanitized via sanitize_pdf_url.",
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
