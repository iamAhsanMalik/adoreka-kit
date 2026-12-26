//! Static API specs for Overlays & Dialogs (part 2: remaining 5 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const HOVER_CARD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Hover Card",
    description: "Non-modal preview region revealed on pointer hover or keyboard focus with Escape dismissal and side/align tokens.",
    badge: Some("Region"),
    styled_code: "use adoreka_kit::ui::hover_card;\nrsx! { hover_card::Root { open: None, hover_card::Trigger { \"@handle\" } hover_card::Popup { \"Profile summary\" } } }",
    headless_code: "// Works with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::media_lightbox::*;\nrsx! { MediaLightbox { open, items, active_index, on_close, on_change_index } }",
    headless_code: "// Same API without AdorekaStyles.",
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

pub const POPOVER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Popover",
    description: "Accessible floating dialog popover with side/align attributes, outside-click dismissal, and Escape listener.",
    badge: Some("Side/Align"),
    styled_code: "use adoreka_kit::ui::{ContentAlign, ContentSide, popover};\nrsx! { popover::Root { open: None, popover::Trigger { \"Open\" } popover::Popup { side: ContentSide::Bottom, align: ContentAlign::Start, popover::Title { \"Info\" } popover::Close { \"Close\" } } } }",
    headless_code: "// Unstyled role=\"dialog\" popover.",
    anatomy: "popover::Root { Trigger {} Popup { Title {} Description {} Close {} } }",
    parts: &[
        PartRow {
            name: "popover::Root / Trigger",
            role: "button",
            desc: "Toggles dialog visibility.",
        },
        PartRow {
            name: "popover::Popup (Content) / Title / Description / Close",
            role: "dialog/div/p/button",
            desc: "Floating panel parts.",
        },
    ],
    props: &[PropRow {
        name: "side / align",
        ty: "ContentSide / ContentAlign",
        default: "Bottom / Center",
        desc: "Placement attributes.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-side / data-align / data-state",
        values: "open|closed",
        target: "popover-popup",
        desc: "Placement and state.",
    }],
    keys: &[KeyRow { key: "Escape", scope: "popover-popup", behavior: "Closes popover." }],
    a11y_notes: "Wires aria-haspopup=\"dialog\", aria-controls, aria-labelledby, and aria-describedby.",
};

pub const PORTAL_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Portal",
    description: "Declarative tree relocation primitive pairing PortalIn source content with a PortalOut host via use_portal().",
    badge: Some("Hook"),
    styled_code: "use adoreka_kit::ui::portal;\nlet target = portal::use_portal();\nrsx! { portal::PortalIn { portal: target, \"Moved\" } portal::PortalOut { portal: target } }",
    headless_code: "// Zero DOM wrapper overhead.",
    anatomy: "let id = use_portal(); PortalIn { portal: id, children } ... PortalOut { portal: id }",
    parts: &[
        PartRow {
            name: "use_portal()",
            role: "hook",
            desc: "Allocates a scoped PortalId cleaned up on unmount.",
        },
        PartRow {
            name: "PortalIn / PortalOut",
            role: "virtual",
            desc: "Source sender and destination host.",
        },
    ],
    props: &[PropRow {
        name: "portal",
        ty: "PortalId",
        default: "required",
        desc: "Handle linking sender and host.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "none",
        values: "virtual",
        target: "PortalIn/PortalOut",
        desc: "Emits only projected children.",
    }],
    keys: &[],
    a11y_notes: "Pure Dioxus context projection; preserves child ARIA attributes untouched.",
};

pub const TOOLTIP_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Tooltip",
    description: "Non-interactive hint popup triggered on pointer enter or keyboard focus and wired to its trigger via aria-describedby.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::tooltip;\nrsx! { tooltip::Root { open: None, tooltip::Trigger { \"Info\" } tooltip::Popup { \"Helpful copy\" } } }",
    headless_code: "// Omit AdorekaStyles for unstyled role=\"tooltip\".",
    anatomy: "tooltip::Root { Trigger {} Popup { side, align } }",
    parts: &[
        PartRow {
            name: "tooltip::Root / Trigger",
            role: "button",
            desc: "Shows tooltip on hover/focus.",
        },
        PartRow {
            name: "tooltip::Popup (Content)",
            role: "tooltip",
            desc: "Accessible hint bubble.",
        },
    ],
    props: &[PropRow {
        name: "side / align",
        ty: "ContentSide / ContentAlign",
        default: "Top / Center",
        desc: "Placement tokens.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-side / data-align / data-state",
        values: "open|closed",
        target: "tooltip-popup",
        desc: "Placement and open state.",
    }],
    keys: &[KeyRow {
        key: "Focus / Blur / Escape",
        scope: "tooltip-trigger",
        behavior: "Shows, hides, or dismisses tooltip.",
    }],
    a11y_notes: "Satisfies WCAG 1.4.13 (hoverable, dismissible via Escape, focus-accessible).",
};
