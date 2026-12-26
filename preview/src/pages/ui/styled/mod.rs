//! Dedicated per-component documentation pages for all 5 styled wrappers.

mod demos;
mod specs;

use super::doc_shell::UiComponentEntry;

/// Registry entries for the 5 opt-in styled primitives in `adoreka-components`.
pub const STYLED_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-button",
        hash: "/ui/button",
        label: "Button & IconButton",
        group: "Styled Primitives",
        badge: Some("5×4"),
        summary: "5 semantic variants × 4 sizes, loading/disabled states, and IconButton.",
        spec: &specs::BUTTON_SPEC,
        render: demos::render_button,
    },
    UiComponentEntry {
        id: "ui-badge",
        hash: "/ui/badge",
        label: "Badge",
        group: "Styled Primitives",
        badge: Some("8"),
        summary: "8 semantic tone variants × 2 sizes with optional dot and remove button.",
        spec: &specs::BADGE_SPEC,
        render: demos::render_badge,
    },
    UiComponentEntry {
        id: "ui-card",
        hash: "/ui/card",
        label: "Card",
        group: "Styled Primitives",
        badge: Some("4"),
        summary: "4 surface variants with Header, Title, Description, Content, and Footer.",
        spec: &specs::CARD_SPEC,
        render: demos::render_card,
    },
    UiComponentEntry {
        id: "ui-input",
        hash: "/ui/input",
        label: "Input & Textarea",
        group: "Styled Primitives",
        badge: Some("3"),
        summary: "3 control sizes, invalid & disabled states, and multi-line Textarea.",
        spec: &specs::INPUT_SPEC,
        render: demos::render_input,
    },
    UiComponentEntry {
        id: "ui-theme-styled",
        hash: "/ui/theme-styled",
        label: "AdorekaTheme",
        group: "Styled Primitives",
        badge: Some("Tokens"),
        summary: "Scoped Light/Dark color modes and Comfortable/Compact density tokens.",
        spec: &specs::THEME_SPEC,
        render: demos::render_theme_styled,
    },
];
