//! Static API specs for Overlays & Dialogs (part 2: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const HOVER_CARD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Hover Card",
    description: "Non-modal preview region revealed on pointer hover or keyboard focus with Escape dismissal and side/align tokens.",
    badge: Some("Region"),
    styled_code: r#"use adoreka_kit::ui::{ContentAlign, ContentSide, hover_card};
use dioxus::prelude::*;

#[component]
pub fn AuthorHoverCard() -> Element {
    rsx! {
        hover_card::Root { open: None,
            hover_card::Trigger { "@adoreka" }
            hover_card::Popup { side: ContentSide::Bottom, align: ContentAlign::Start,
                strong { "Adoreka Kit" }
                p { "Headless Dioxus 0.8 UI, Charts & Data Grid." }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::hover_card;
use dioxus::prelude::*;

#[component]
pub fn HeadlessHoverCard() -> Element {
    rsx! {
        hover_card::Root { open: None,
            hover_card::Trigger { "@adoreka" }
            hover_card::Popup { "Profile summary" }
        }
    }
}"#,
    anatomy: "hover_card::Root { Trigger {} Popup { side, align } }",
    parts: &[
        PartRow {
            name: "hover_card::Root / Trigger",
            role: "button",
            desc: "Opens on hover/focus.",
        },
        PartRow { name: "hover_card::Popup", role: "region", desc: "Floating preview card." },
    ],
    props: &[PropRow {
        name: "side / align",
        ty: "ContentSide / ContentAlign",
        default: "Bottom / Center",
        desc: "Placement tokens.",
    }],
    variants_info: &[PropRow {
        name: "ContentSide / ContentAlign",
        ty: "enum",
        default: "Bottom / Center",
        desc: "Top|Right|Bottom|Left · Start|Center|End",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-side / data-align / data-state",
        values: "top|right|bottom|left",
        target: "hover-card-popup",
        desc: "Placement and open state.",
    }],
    keys: &[KeyRow {
        key: "Focus / Blur / Escape",
        scope: "hover-card-trigger",
        behavior: "Opens, closes, or dismisses.",
    }],
    a11y_notes: "Supports keyboard focus alongside mouse hover (never mouse-only).",
};

pub const MEDIA_LIGHTBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Media Lightbox",
    description: "Accessible gallery modal supporting 6 media modalities: Image, Video, Audio, PDF, Archive, and Code snippets.",
    badge: Some("6 kinds"),
    styled_code: r#"use adoreka_kit::ui::media_lightbox::{LightboxItem, MediaLightbox};
use dioxus::prelude::*;

#[component]
pub fn PreviewLightbox() -> Element {
    let mut open = use_signal(|| false);
    let mut index = use_signal(|| 0_usize);
    let items = vec![
        LightboxItem::code("main.rs", "fn main() { println!(\"Adoreka\"); }"),
    ];
    rsx! {
        button { onclick: move |_| open.set(true), "Open Lightbox" }
        MediaLightbox {
            open: *open.read(),
            items,
            active_index: *index.read(),
            on_close: move |()| open.set(false),
            on_change_index: move |i| index.set(i),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::media_lightbox::{LightboxItem, MediaLightbox};
use dioxus::prelude::*;

#[component]
pub fn HeadlessLightbox() -> Element {
    let mut open = use_signal(|| false);
    let mut index = use_signal(|| 0_usize);
    let items = vec![LightboxItem::code("lib.rs", "// Headless preview")];
    rsx! {
        MediaLightbox {
            open: *open.read(),
            items,
            active_index: *index.read(),
            on_close: move |()| open.set(false),
            on_change_index: move |i| index.set(i),
        }
    }
}"#,
    anatomy: "MediaLightbox { open, items: Vec<LightboxItem>, active_index, on_close, on_change_index }",
    parts: &[PartRow {
        name: "MediaLightbox",
        role: "dialog",
        desc: "Header, modality stage, prev/next nav, and caption.",
    }],
    props: &[
        PropRow {
            name: "items",
            ty: "Vec<LightboxItem>",
            default: "required",
            desc: "Ordered gallery entries.",
        },
        PropRow {
            name: "active_index",
            ty: "usize",
            default: "0",
            desc: "Currently visible item index.",
        },
    ],
    variants_info: &[PropRow {
        name: "LightboxMediaKind",
        ty: "enum",
        default: "Image",
        desc: "Image | Video | Audio | Pdf | Archive | Code",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-kind",
        values: "image | video | audio | pdf | archive | code",
        target: "media-lightbox",
        desc: "Active modality token.",
    }],
    keys: &[KeyRow {
        key: "ArrowLeft / ArrowRight / Escape",
        scope: "media-lightbox",
        behavior: "Steps gallery items or closes modal.",
    }],
    a11y_notes: "Image stage always binds alt text; close/prev/next buttons carry descriptive aria-labels.",
};
