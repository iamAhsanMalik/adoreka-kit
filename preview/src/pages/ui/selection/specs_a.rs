//! Static API specs for Selection & Search (part 1: combobox, command, dropzone, toolbar, listbox).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const COMBOBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Combobox",
    description: "Filterable autocomplete input paired with a popup listbox, aria-activedescendant tracking, and outside/Escape dismissal.",
    badge: Some("ARIA"),
    styled_code: r#"use adoreka_kit::ui::combobox;
use dioxus::prelude::*;

#[component]
pub fn FrameworkCombobox() -> Element {
    let mut picked = use_signal(|| "Dioxus 0.8".to_owned());
    rsx! {
        combobox::Root::<String> {
            open: None,
            default_value: Some("Dioxus 0.8".to_owned()),
            on_value_change: move |v: String| picked.set(v),
            combobox::Input { placeholder: "Pick framework…" }
            combobox::Popup {
                combobox::Item { index: 0, value: "Dioxus 0.8".to_owned(),
                    combobox::ItemIndicator { "✓" }
                    "Dioxus 0.8"
                }
                combobox::Item { index: 1, value: "Rust 2024".to_owned(),
                    combobox::ItemIndicator { "✓" }
                    "Rust 2024"
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::combobox;
use dioxus::prelude::*;

#[component]
pub fn HeadlessCombobox() -> Element {
    rsx! {
        combobox::Root::<String> { open: None,
            combobox::Input { placeholder: "Search…" }
            combobox::Popup {
                combobox::Item { index: 0, value: "dioxus".to_owned(), "Dioxus 0.8" }
            }
        }
    }
}"#,
    anatomy: "combobox::Root<T> { Input {} Popup { Item { ItemIndicator {} } Empty {} } }",
    parts: &[
        PartRow {
            name: "combobox::Root<T>",
            role: "div",
            desc: "Coordinates open, query, selection, and dismiss.",
        },
        PartRow {
            name: "combobox::Input",
            role: "combobox",
            desc: "Text filter input with aria-activedescendant.",
        },
        PartRow {
            name: "combobox::Popup / Item / ItemIndicator / Empty",
            role: "listbox/option",
            desc: "Suggestion list and states.",
        },
    ],
    props: &[
        PropRow {
            name: "open",
            ty: "ReadSignal<Option<bool>>",
            default: "None",
            desc: "Controlled popup state.",
        },
        PropRow {
            name: "default_open",
            ty: "bool",
            default: "false",
            desc: "Initial uncontrolled state.",
        },
        PropRow {
            name: "on_value_change",
            ty: "Callback<T>",
            default: "noop",
            desc: "Fires when an item is selected.",
        },
    ],
    variants_info: &[],
    data_attrs: &[
        DataAttrRow {
            attr: "data-slot",
            values: "combobox | combobox-input | combobox-popup | combobox-item | combobox-empty",
            target: "div/input/button",
            desc: "Combobox slots.",
        },
        DataAttrRow {
            attr: "data-highlighted",
            values: "present",
            target: "combobox-item",
            desc: "Active keyboard option.",
        },
    ],
    keys: &[
        KeyRow {
            key: "ArrowDown / ArrowUp",
            scope: "combobox-input",
            behavior: "Moves active option highlight.",
        },
        KeyRow {
            key: "Home / End / Escape",
            scope: "combobox",
            behavior: "Jumps bounds or closes popup.",
        },
    ],
    a11y_notes: "Implements ARIA 1.2 combobox with aria-autocomplete=\"list\", aria-controls, and aria-activedescendant.",
};

pub const COMMAND_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Command",
    description: "Inline filterable action palette primitive with semantic groups, group labels, separators, and disabled commands.",
    badge: Some("Filter"),
    styled_code: r#"use adoreka_kit::ui::command;
use dioxus::prelude::*;

#[component]
pub fn QuickCommandList() -> Element {
    let mut last = use_signal(|| "Ready".to_owned());
    rsx! {
        command::Root { on_select: move |v: String| last.set(v),
            command::Input { placeholder: "Type a command…" }
            command::List {
                command::Group {
                    command::GroupLabel { "Actions" }
                    command::Item { index: 0, value: "new-chart".to_owned(), "New Chart" }
                    command::Item { index: 1, value: "export-csv".to_owned(), "Export CSV" }
                }
                command::Separator {}
                command::Group {
                    command::GroupLabel { "Settings" }
                    command::Item { index: 2, value: "disabled".to_owned(), disabled: true, "Disabled" }
                }
            }
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::command;
use dioxus::prelude::*;

#[component]
pub fn HeadlessCommand() -> Element {
    rsx! {
        command::Root { on_select: move |_v: String| {},
            command::Input { placeholder: "Search commands…" }
            command::List {
                command::Item { index: 0, value: "run".to_owned(), "Run" }
            }
        }
    }
}"#,
    anatomy: "command::Root { Input {} List { Group { GroupLabel {} Item {} } Separator {} Empty {} } }",
    parts: &[
        PartRow {
            name: "command::Root",
            role: "div",
            desc: "Shares query, focus index, and on_select.",
        },
        PartRow {
            name: "command::Input / List",
            role: "combobox/listbox",
            desc: "Command search and results.",
        },
        PartRow {
            name: "command::Group / GroupLabel / Item / Separator / Empty",
            role: "group/option/presentation",
            desc: "Grouped actions.",
        },
    ],
    props: &[
        PropRow {
            name: "on_select",
            ty: "Callback<String>",
            default: "noop",
            desc: "Called with activated command value.",
        },
        PropRow {
            name: "Item::disabled",
            ty: "ReadSignal<bool>",
            default: "false",
            desc: "Disables individual command.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-selected / data-disabled",
        values: "present",
        target: "command-item",
        desc: "Highlight and disabled state.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Home / End",
        scope: "command-input",
        behavior: "Moves keyboard highlight.",
    }],
    a11y_notes: "Links input to listbox via aria-controls and exposes aria-selected on items.",
};

pub const FILE_DROPZONE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "File Dropzone",
    description: "Accessible drag-and-drop file picker backed by native <label> and <input type=\"file\"> with per-file upload lifecycle states.",
    badge: Some("Upload"),
    styled_code: r#"use adoreka_kit::ui::file_dropzone::{DropzoneFile, DropzoneFileStatus, FileDropzone};
use dioxus::prelude::*;

#[component]
pub fn DatasetDropzone() -> Element {
    let mut files = use_signal(|| vec![
        DropzoneFile::new("metrics.csv").size_label("1.4 MB").status(DropzoneFileStatus::Uploaded),
    ]);
    rsx! {
        FileDropzone {
            title: "Drop CSV or JSON datasets here",
            hint: "Max 25 MB per file",
            accept: ".csv,.json",
            files: files.read().clone(),
            on_files_selected: move |names: Vec<String>| {
                files.with_mut(|list| list.extend(names.into_iter().map(DropzoneFile::new)));
            },
            on_remove_file: move |idx: usize| {
                files.with_mut(|list| if idx < list.len() { list.remove(idx); });
            },
        }
    }
}"#,
    headless_code: r#"use adoreka_kit::ui::file_dropzone::{DropzoneFile, FileDropzone};
use dioxus::prelude::*;

#[component]
pub fn HeadlessDropzone() -> Element {
    let files: Vec<DropzoneFile> = Vec::new();
    rsx! {
        FileDropzone {
            accept: ".csv,.json",
            files,
            on_files_selected: move |_| {},
            on_remove_file: move |_| {},
        }
    }
}"#,
    anatomy: "FileDropzone { id, accept, multiple, disabled, title, hint, files, on_files_selected, on_remove_file }",
    parts: &[PartRow {
        name: "FileDropzone",
        role: "label/input/ul",
        desc: "Drop target, native file input, and status list.",
    }],
    props: &[
        PropRow {
            name: "accept / multiple",
            ty: "Option<String> / bool",
            default: "None / true",
            desc: "File type filter and multi-pick.",
        },
        PropRow {
            name: "files",
            ty: "Vec<DropzoneFile>",
            default: "[]",
            desc: "Entries with size_label and status.",
        },
    ],
    variants_info: &[PropRow {
        name: "DropzoneFileStatus",
        ty: "enum",
        default: "Queued",
        desc: "Queued | Uploading | Uploaded | Error",
    }],
    data_attrs: &[
        DataAttrRow {
            attr: "data-dragging / data-disabled",
            values: "present",
            target: "file-dropzone",
            desc: "Interaction state flags.",
        },
        DataAttrRow {
            attr: "data-status",
            values: "queued | uploading | uploaded | error",
            target: "file-dropzone-item",
            desc: "Upload lifecycle token.",
        },
    ],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "file-dropzone-target",
        behavior: "Opens native file browser.",
    }],
    a11y_notes: "Every remove button includes an explicit aria-label naming the file.",
};
