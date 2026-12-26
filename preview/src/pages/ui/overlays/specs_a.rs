//! Static API specs for Overlays & Dialogs (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ALERT_DIALOG_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Alert Dialog",
    description: "Blocking WAI-ARIA alertdialog requiring explicit user confirmation or cancellation with focus trap and scroll lock.",
    badge: Some("Modal"),
    styled_code: "use adoreka_kit::ui::alert_dialog;\nrsx! { alert_dialog::Root { open: None, alert_dialog::Trigger { \"Delete\" } alert_dialog::Backdrop {} alert_dialog::Popup { alert_dialog::Title { \"Confirm?\" } alert_dialog::Description { \"Irreversible.\" } alert_dialog::Actions { alert_dialog::Close { \"Cancel\" } alert_dialog::Action { \"Delete\" } } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled role=\"alertdialog\".",
    anatomy: "alert_dialog::Root { Trigger {} Backdrop {} Popup { Title {} Description {} Actions { Close {} Action {} } } }",
    parts: &[
        PartRow {
            name: "alert_dialog::Root / Trigger",
            role: "button",
            desc: "State coordinator and dialog trigger.",
        },
        PartRow {
            name: "alert_dialog::Popup (Content)",
            role: "alertdialog",
            desc: "Modal focus-trapped surface.",
        },
        PartRow {
            name: "alert_dialog::Title / Description / Actions / Action / Close",
            role: "h2/p/button",
            desc: "Labelled dialog controls.",
        },
    ],
    props: &[PropRow {
        name: "open / default_open",
        ty: "ReadSignal<Option<bool>> / bool",
        default: "None / false",
        desc: "Visibility control.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "alert-dialog-trigger | -backdrop | -popup | -title | -description | -actions | -action | -close",
        target: "all parts",
        desc: "AlertDialog slots.",
    }],
    keys: &[KeyRow {
        key: "Escape / Tab",
        scope: "alert-dialog-popup",
        behavior: "Closes dialog or cycles trapped focus.",
    }],
    a11y_notes: "Links aria-labelledby and aria-describedby automatically; locks background scroll while open.",
};

pub const COMMAND_PALETTE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Command Palette",
    description: "Modal ⌘K command launcher with live substring filtering, grouped commands, subtitles, and keyboard shortcut badges.",
    badge: Some("⌘K"),
    styled_code: "use adoreka_kit::ui::command_palette::*;\nrsx! { CommandPaletteFrame { open, items, on_close, on_select } }",
    headless_code: "// Works unstyled without AdorekaStyles.",
    anatomy: "CommandPaletteFrame { open, items: Vec<CommandItem>, placeholder, empty_text, on_close, on_select }",
    parts: &[PartRow {
        name: "CommandPaletteFrame",
        role: "dialog/combobox/listbox",
        desc: "Modal palette with search and listbox.",
    }],
    props: &[
        PropRow {
            name: "items",
            ty: "Vec<CommandItem>",
            default: "required",
            desc: "Commands with id, label, group, subtitle, shortcut.",
        },
        PropRow {
            name: "on_select / on_close",
            ty: "Option<EventHandler<...>>",
            default: "None",
            desc: "Selection and dismiss handlers.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-active / data-group",
        values: "present / string",
        target: "command-palette-item",
        desc: "Active highlight and group.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Enter / Escape",
        scope: "command-palette",
        behavior: "Navigates, executes, or closes.",
    }],
    a11y_notes: "Uses role=\"dialog\" with aria-modal=\"true\", linked combobox input, and polite empty status.",
};

pub const CONFIRM_DIALOG_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Confirm Dialog",
    description: "Single-call confirmation alertdialog supporting Neutral, Warning, and Danger semantic tones plus async loading state.",
    badge: Some("3 tones"),
    styled_code: "use adoreka_kit::ui::confirm_dialog::*;\nrsx! { ConfirmDialog { open, tone: ConfirmTone::Danger, title: \"Delete item?\", on_confirm, on_cancel } }",
    headless_code: "// Same API without AdorekaStyles.",
    anatomy: "ConfirmDialog { open, title, description, tone, loading, confirm_label, cancel_label, on_confirm, on_cancel }",
    parts: &[PartRow {
        name: "ConfirmDialog",
        role: "alertdialog",
        desc: "Modal confirmation surface with cancel/confirm buttons.",
    }],
    props: &[
        PropRow {
            name: "tone",
            ty: "ConfirmTone",
            default: "Neutral",
            desc: "Semantic intent tone.",
        },
        PropRow {
            name: "loading",
            ty: "bool",
            default: "false",
            desc: "Disables actions and sets aria-busy.",
        },
    ],
    variants_info: &[PropRow {
        name: "ConfirmTone",
        ty: "enum",
        default: "Neutral",
        desc: "Neutral | Warning | Danger",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-tone / data-loading",
        values: "neutral|warning|danger",
        target: "confirm-dialog",
        desc: "Tone and busy flags.",
    }],
    keys: &[KeyRow {
        key: "Escape",
        scope: "confirm-dialog",
        behavior: "Cancels when not loading.",
    }],
    a11y_notes: "Prevents Escape dismissal during loading and announces busy state via aria-busy.",
};

pub const CONTEXT_MENU_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Context Menu",
    description: "Right-click popup menu clamped to viewport coordinates with Escape dismissal and roving Arrow-key item focus.",
    badge: Some("Menu"),
    styled_code: "use adoreka_kit::ui::context_menu;\nrsx! { context_menu::Root { open: None, context_menu::Trigger { \"Right-click\" } context_menu::Popup { context_menu::Item { index: 0, \"Copy\" } } } }",
    headless_code: "// Works with zero CSS.",
    anatomy: "context_menu::Root { Trigger {} Popup { Item { index, disabled, on_select } } }",
    parts: &[
        PartRow {
            name: "context_menu::Root / Trigger",
            role: "div",
            desc: "Captures contextmenu coordinates.",
        },
        PartRow {
            name: "context_menu::Popup / Item",
            role: "menu/menuitem",
            desc: "Clamped floating menu.",
        },
    ],
    props: &[PropRow {
        name: "Item::index",
        ty: "usize",
        default: "required",
        desc: "Roving focus index.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-disabled",
        values: "open|closed",
        target: "context-menu",
        desc: "Open and disabled states.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Home / End / Escape",
        scope: "context-menu-popup",
        behavior: "Navigates or closes menu.",
    }],
    a11y_notes: "Clamps popup to viewport bounds using pure-Rust geometry helpers.",
};

pub const DIALOG_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Dialog",
    description: "Modal or non-modal dialog supporting focus trapping, scroll lock, backdrop, Escape stack, and outside click dismissal.",
    badge: Some("Focus Trap"),
    styled_code: "use adoreka_kit::ui::dialog;\nrsx! { dialog::Root { open: None, is_modal: true, dialog::Trigger { \"Open\" } dialog::Backdrop {} dialog::Popup { dialog::Title { \"Title\" } dialog::Description { \"Body\" } dialog::Close { \"Close\" } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled role=\"dialog\".",
    anatomy: "dialog::Root { Trigger {} Backdrop {} Popup { Title {} Description {} Close {} } }",
    parts: &[
        PartRow {
            name: "dialog::Root / Trigger / Backdrop",
            role: "button",
            desc: "Open state and trigger.",
        },
        PartRow { name: "dialog::Popup (Content)", role: "dialog", desc: "Focus-trapped surface." },
        PartRow {
            name: "dialog::Title / Description / Close",
            role: "h2/p/button",
            desc: "Accessible header and close control.",
        },
    ],
    props: &[PropRow {
        name: "is_modal",
        ty: "bool",
        default: "true",
        desc: "Sets aria-modal=\"true|false\".",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-open",
        values: "open|closed",
        target: "dialog-popup",
        desc: "Visibility state.",
    }],
    keys: &[KeyRow {
        key: "Escape / Tab",
        scope: "dialog-popup",
        behavior: "Dismisses or cycles focus inside modal.",
    }],
    a11y_notes: "Wires aria-labelledby, aria-describedby, aria-modal, and focus trapping automatically.",
};

pub const DRAWER_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Drawer",
    description: "Slide-over modal sheet anchored to Left, Right, Top, or Bottom viewport edges with optional Handle bar.",
    badge: Some("4 sides"),
    styled_code: "use adoreka_kit::ui::drawer::{self, DrawerSide};\nrsx! { drawer::Root { open: None, side: DrawerSide::Right, drawer::Trigger { \"Open\" } drawer::Backdrop {} drawer::Popup { drawer::Handle {} drawer::Title { \"Sheet\" } drawer::Close { \"Close\" } } } }",
    headless_code: "// Unstyled dialog anchored by data-side.",
    anatomy: "drawer::Root { Trigger {} Backdrop {} Popup { Handle {} Title {} Description {} Close {} } }",
    parts: &[
        PartRow {
            name: "drawer::Root / Trigger / Backdrop",
            role: "button",
            desc: "State and edge config.",
        },
        PartRow {
            name: "drawer::Popup / Handle / Title / Description / Close",
            role: "dialog/h2/p/button",
            desc: "Sheet surface and controls.",
        },
    ],
    props: &[PropRow {
        name: "side",
        ty: "DrawerSide",
        default: "Right",
        desc: "Viewport anchor edge.",
    }],
    variants_info: &[PropRow {
        name: "DrawerSide",
        ty: "enum",
        default: "Right",
        desc: "Left | Right | Top | Bottom",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-side",
        values: "left | right | top | bottom",
        target: "drawer-popup",
        desc: "Slide-in anchor side.",
    }],
    keys: &[KeyRow {
        key: "Escape / Tab",
        scope: "drawer-popup",
        behavior: "Dismisses sheet or cycles trapped focus.",
    }],
    a11y_notes: "Uses role=\"dialog\", aria-modal=\"true\", focus trap, and scroll lock.",
};
