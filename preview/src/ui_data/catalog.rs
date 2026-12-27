//! Static catalog tables for the UI pillar API & Accessibility reference page.

use dx_docs_kit::prelude::PartRow;

use crate::charts_data::{KeyRow, TokenRow};

/// High-level grouping of all 106 headless primitive families in `adoreka-headless`.
pub const UI_PRIMITIVE_FAMILIES: &[PartRow] = &[
    PartRow {
        name: "Core Controls",
        role: "14 primitives",
        desc: "accordion, alert, aspect_ratio, avatar, checkbox, collapsible, copy_button, empty_state, kbd, label, loading_state, separator, spinner, split_button",
    },
    PartRow {
        name: "Selection & Toggle",
        role: "8 primitives",
        desc: "choice_cards, listbox, radio_group, rating, switch, theme_toggle, toggle, toggle_group",
    },
    PartRow {
        name: "Forms & Pickers",
        role: "14 primitives",
        desc: "calendar, color_picker, combobox, date_picker, field, fieldset, file_dropzone, form_field, number_field, otp_input, password_input, search_field, select, tag_input",
    },
    PartRow {
        name: "Overlays & Dialogs",
        role: "9 primitives",
        desc: "alert_dialog, command_palette, confirm_dialog, context_menu, dialog, drawer, hover_card, media_lightbox, popover",
    },
    PartRow {
        name: "Menus & Navigation",
        role: "14 primitives",
        desc: "app_shell, breadcrumb, dropdown_menu, language_switcher, menubar, mobile_bottom_nav, navbar, page_header, sidebar_frame, stepper, switcher, tabs, toolbar, topbar_frame",
    },
    PartRow {
        name: "Workspace & Layout",
        role: "14 primitives",
        desc: "carousel, command, description_list, diff, dock, drag_and_drop_list, editor, grid_layout, list, resizable, scroll_area, status_bar, tree_view, virtual_list",
    },
    PartRow {
        name: "Feedback & Data",
        role: "15 primitives",
        desc: "code_block, filter_toolbar, meter, notifications, portal, pricing, progress, qr_code, questionnaire, slider, stat_card, table_pagination, tag_group, timeline, toast",
    },
    PartRow {
        name: "Media, Chat & Prefs",
        role: "17 primitives",
        desc: "attachment, audio_player, bubble, image, markdown, marker, message, message_scroller, pdf_viewer, settings, sound, text_view, theme, time_field, tooltip, user_menu, video_player",
    },
];

/// Canonical `--kit-*` design tokens defined in `@layer adoreka.tokens`.
pub const UI_CSS_TOKENS: &[TokenRow] = &[
    TokenRow {
        token: "--kit-canvas",
        dark: "#0f1013",
        light: "#f7f7f8",
        usage: "Outer application canvas background.",
    },
    TokenRow {
        token: "--kit-surface",
        dark: "#17171c",
        light: "#ffffff",
        usage: "Primary card, input, and sidebar surface.",
    },
    TokenRow {
        token: "--kit-surface-elevated",
        dark: "#1e1e25",
        light: "#ffffff",
        usage: "Floating popovers, menus, dialogs, and toasts.",
    },
    TokenRow {
        token: "--kit-fg",
        dark: "#e2e2e7",
        light: "#111113",
        usage: "Primary foreground text color.",
    },
    TokenRow {
        token: "--kit-fg-secondary",
        dark: "#a1a1ae",
        light: "#4b4b55",
        usage: "Supporting copy, labels, and subtle controls.",
    },
    TokenRow {
        token: "--kit-accent",
        dark: "#e2e2e7",
        light: "#18181b",
        usage: "Primary buttons, active pills, and indicators.",
    },
    TokenRow {
        token: "--kit-border",
        dark: "#26262e",
        light: "#e4e4e8",
        usage: "Hairline borders and section dividers.",
    },
    TokenRow {
        token: "--kit-focus",
        dark: "#e2e2e7",
        light: "#18181b",
        usage: "Keyboard :focus-visible outline ring color.",
    },
    TokenRow {
        token: "--kit-h-control",
        dark: "42px / 34px",
        light: "42px / 34px",
        usage: "Default control height (comfortable / compact).",
    },
    TokenRow {
        token: "--kit-ease",
        dark: "cubic-bezier(0.16,1,0.3,1)",
        light: "cubic-bezier(0.16,1,0.3,1)",
        usage: "Standard transition easing curve.",
    },
];

/// Keyboard & WAI-ARIA interaction guarantees shared across UI primitives.
pub const UI_KEYS: &[KeyRow] = &[
    KeyRow {
        key: "Arrow Keys",
        scope: "ChoiceCards / Tabs / Menus",
        behavior: "Roving tabindex movement across enabled options and triggers.",
    },
    KeyRow {
        key: "Home / End",
        scope: "ChoiceCards / Listbox / Slider",
        behavior: "Jumps focus directly to the first or last enabled item.",
    },
    KeyRow {
        key: "Enter / Space",
        scope: "Buttons / Switches / Radios",
        behavior: "Native <button> activation with explicit aria-pressed / aria-checked.",
    },
    KeyRow {
        key: "Escape",
        scope: "Dialogs / Popovers / Palettes",
        behavior: "Dismisses active overlay via Escape handler and sibling backdrop.",
    },
    KeyRow {
        key: "Comma / Backspace",
        scope: "TagInput",
        behavior: "Commits trimmed tag on Enter/comma; Backspace removes last tag.",
    },
];
