//! Dedicated per-component documentation pages for all 11 Overlays & Dialogs primitives.

mod demos;
mod specs_a;
mod specs_a2;
mod specs_b;
mod specs_b2;

use super::doc_shell::UiComponentEntry;

/// Registry entries for all 11 Overlays & Dialogs primitives in `adoreka-headless`.
pub const OVERLAYS_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-alert-dialog",
        hash: "/ui/alert-dialog",
        label: "Alert Dialog",
        group: "Overlays & Dialogs",
        badge: Some("Modal"),
        summary: "Blocking alertdialog requiring explicit confirmation or cancel action.",
        spec: &specs_a::ALERT_DIALOG_SPEC,
        render: demos::render_alert_dialog,
    },
    UiComponentEntry {
        id: "ui-command-palette",
        hash: "/ui/command-palette",
        label: "Command Palette",
        group: "Overlays & Dialogs",
        badge: Some("⌘K"),
        summary: "Modal keyboard-driven command palette with search filtering and shortcuts.",
        spec: &specs_a::COMMAND_PALETTE_SPEC,
        render: demos::render_command_palette,
    },
    UiComponentEntry {
        id: "ui-confirm-dialog",
        hash: "/ui/confirm-dialog",
        label: "Confirm Dialog",
        group: "Overlays & Dialogs",
        badge: Some("3 tones"),
        summary: "High-level confirmation alertdialog with Neutral, Danger, and Warning tones.",
        spec: &specs_a::CONFIRM_DIALOG_SPEC,
        render: demos::render_confirm_dialog,
    },
    UiComponentEntry {
        id: "ui-context-menu",
        hash: "/ui/context-menu",
        label: "Context Menu",
        group: "Overlays & Dialogs",
        badge: Some("Menu"),
        summary: "Viewport-clamped right-click menu with roving Arrow-key focus.",
        spec: &specs_a2::CONTEXT_MENU_SPEC,
        render: demos::render_context_menu,
    },
    UiComponentEntry {
        id: "ui-dialog",
        hash: "/ui/dialog",
        label: "Dialog",
        group: "Overlays & Dialogs",
        badge: Some("Focus Trap"),
        summary: "Modal or non-modal dialog with focus trap, scroll lock, and Escape stack.",
        spec: &specs_a2::DIALOG_SPEC,
        render: demos::render_dialog,
    },
    UiComponentEntry {
        id: "ui-drawer",
        hash: "/ui/drawer",
        label: "Drawer",
        group: "Overlays & Dialogs",
        badge: Some("4 sides"),
        summary: "Slide-over sheet supporting Left, Right, Top, and Bottom edges plus Handle.",
        spec: &specs_a2::DRAWER_SPEC,
        render: demos::render_drawer,
    },
    UiComponentEntry {
        id: "ui-hover-card",
        hash: "/ui/hover-card",
        label: "Hover Card",
        group: "Overlays & Dialogs",
        badge: Some("Region"),
        summary: "Hover- or focus-triggered preview card with side and align placement.",
        spec: &specs_b::HOVER_CARD_SPEC,
        render: demos::render_hover_card,
    },
    UiComponentEntry {
        id: "ui-media-lightbox",
        hash: "/ui/media-lightbox",
        label: "Media Lightbox",
        group: "Overlays & Dialogs",
        badge: Some("6 kinds"),
        summary: "Gallery modal previewing Image, Video, Audio, PDF, Code, and Archive items.",
        spec: &specs_b::MEDIA_LIGHTBOX_SPEC,
        render: demos::render_media_lightbox,
    },
    UiComponentEntry {
        id: "ui-popover",
        hash: "/ui/popover",
        label: "Popover",
        group: "Overlays & Dialogs",
        badge: Some("Side/Align"),
        summary: "Floating dialog popover with configurable side/align and outside dismiss.",
        spec: &specs_b2::POPOVER_SPEC,
        render: demos::render_popover,
    },
    UiComponentEntry {
        id: "ui-portal",
        hash: "/ui/portal",
        label: "Portal",
        group: "Overlays & Dialogs",
        badge: Some("Hook"),
        summary: "Declarative PortalIn/PortalOut host relocation via use_portal().",
        spec: &specs_b2::PORTAL_SPEC,
        render: demos::render_portal,
    },
    UiComponentEntry {
        id: "ui-tooltip",
        hash: "/ui/tooltip",
        label: "Tooltip",
        group: "Overlays & Dialogs",
        badge: Some("ARIA"),
        summary: "Accessible hover/focus tooltip wired via aria-describedby and Escape.",
        spec: &specs_b2::TOOLTIP_SPEC,
        render: demos::render_tooltip,
    },
];
