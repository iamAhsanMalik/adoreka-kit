//! Static API specs for Overlays & Dialogs (part 2b: Popover, Portal, Tooltip).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const POPOVER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Popover",
    description: "Accessible floating dialog popover with side/align attributes, outside-click dismissal, and Escape listener.",
    badge: Some("Side/Align"),
    styled_code: r#"use adoreka_kit::ui::{ContentAlign, ContentSide, popover};
use dioxus::prelude::*;

#[component]
pub fn SettingsPopover() -> Element {
    rsx! {
        popover::Root { open: None,
            popover::Trigger { "Bottom Start" }
            popover::Popup { side: ContentSide::Bottom, align: ContentAlign::Start,
                popover::Title { "Display Settings" }
                popover::Description { "Anchored cleanly to the trigger edge." }
                popover::Close { "Done" }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::popover;
use dioxus::prelude::*;

#[component]
pub fn HeadlessPopover() -> Element {
    rsx! {
        popover::Root { open: None,
            popover::Trigger { "Open" }
            popover::Popup {
                popover::Title { "Info" }
                popover::Close { "Close" }
            }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::portal;
use dioxus::prelude::*;

#[component]
pub fn TeleportedBanner() -> Element {
    let target = portal::use_portal();
    let mut active = use_signal(|| true);
    rsx! {
        button { onclick: move |_| active.toggle(), "Toggle Portal" }
        if *active.read() {
            portal::PortalIn { portal: target, "Teleported into PortalOut" }
        }
        portal::PortalOut { portal: target }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::portal;
use dioxus::prelude::*;

#[component]
pub fn HeadlessPortal() -> Element {
    let target = portal::use_portal();
    rsx! {
        portal::PortalIn { portal: target, "Moved" }
        portal::PortalOut { portal: target }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::{ContentSide, tooltip};
use dioxus::prelude::*;

#[component]
pub fn ActionTooltip() -> Element {
    rsx! {
        tooltip::Root { open: None,
            tooltip::Trigger { "Hover / Focus (Top)" }
            tooltip::Popup { side: ContentSide::Top, "Tooltip anchored on top" }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::tooltip;
use dioxus::prelude::*;

#[component]
pub fn HeadlessTooltip() -> Element {
    rsx! {
        tooltip::Root { open: None,
            tooltip::Trigger { "Info" }
            tooltip::Popup { "Helpful copy" }
        }
    }
}"#,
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
