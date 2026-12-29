//! Static API specs for Overlays & Dialogs (part 1: first 6 primitives).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const ALERT_DIALOG_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Overlays & Dialogs · adoreka-headless",
    title: "Alert Dialog",
    description: "Blocking WAI-ARIA alertdialog requiring explicit user confirmation or cancellation with focus trap and scroll lock.",
    badge: Some("Modal"),
    styled_code: r#"use adoreka_kit::ui::alert_dialog;
use dioxus::prelude::*;

#[component]
pub fn RevokeKeyAlertDialog() -> Element {
    rsx! {
        alert_dialog::Root { open: None,
            alert_dialog::Trigger { "Revoke API Key" }
            alert_dialog::Backdrop {}
            alert_dialog::Popup {
                alert_dialog::Title { "Revoke production key?" }
                alert_dialog::Description { "Connected services will stop authenticating immediately." }
                alert_dialog::Actions {
                    alert_dialog::Close { "Cancel" }
                    alert_dialog::Action { "Revoke Key" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::alert_dialog;
use dioxus::prelude::*;

#[component]
pub fn HeadlessAlertDialog() -> Element {
    rsx! {
        alert_dialog::Root { open: None,
            alert_dialog::Trigger { "Revoke API Key" }
            alert_dialog::Backdrop {}
            alert_dialog::Popup {
                alert_dialog::Title { "Revoke production key?" }
                alert_dialog::Actions {
                    alert_dialog::Close { "Cancel" }
                    alert_dialog::Action { "Revoke Key" }
                }
            }
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::command_palette::{CommandItem, CommandPaletteFrame};
use dioxus::prelude::*;

#[component]
pub fn WorkspaceCommandPalette() -> Element {
    let mut open = use_signal(|| false);
    let items = vec![
        CommandItem::new("new", "New Dashboard", "Workspace").shortcut("⌘N"),
        CommandItem::new("theme", "Toggle Theme", "Preferences").shortcut("⌘T"),
        CommandItem::new("export", "Export CSV", "Data").subtitle("Download view"),
    ];
    rsx! {
        button { onclick: move |_| open.set(true), "Open Command Palette (⌘K)" }
        CommandPaletteFrame {
            open: *open.read(),
            items,
            on_close: move |()| open.set(false),
            on_select: move |_id: String| open.set(false),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::command_palette::{CommandItem, CommandPaletteFrame};
use dioxus::prelude::*;

#[component]
pub fn HeadlessCommandPalette() -> Element {
    let mut open = use_signal(|| false);
    let items = vec![CommandItem::new("new", "New Dashboard", "Workspace")];
    rsx! {
        CommandPaletteFrame {
            open: *open.read(),
            items,
            on_close: move |()| open.set(false),
            on_select: move |_| open.set(false),
        }
    }
}"#,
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
    styled_code: r#"use adoreka_kit::ui::confirm_dialog::{ConfirmDialog, ConfirmTone};
use dioxus::prelude::*;

#[component]
pub fn DeleteConfirmDialog() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        button { onclick: move |_| open.set(true), "Open Danger" }
        ConfirmDialog {
            open: *open.read(),
            tone: ConfirmTone::Danger,
            title: "Danger confirmation".to_owned(),
            description: "This action cannot be undone.".to_owned(),
            confirm_label: "Confirm".to_owned(),
            cancel_label: "Cancel".to_owned(),
            on_confirm: move |()| open.set(false),
            on_cancel: move |()| open.set(false),
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::confirm_dialog::{ConfirmDialog, ConfirmTone};
use dioxus::prelude::*;

#[component]
pub fn HeadlessConfirmDialog() -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        ConfirmDialog {
            open: *open.read(),
            tone: ConfirmTone::Neutral,
            title: "Confirm action".to_owned(),
            on_confirm: move |()| open.set(false),
            on_cancel: move |()| open.set(false),
        }
    }
}"#,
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
