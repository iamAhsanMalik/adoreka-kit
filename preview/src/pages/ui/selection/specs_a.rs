//! Static API specs for Selection & Search (part 1: combobox, command, dropzone, toolbar, listbox).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const COMBOBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Combobox",
    description: "Filterable autocomplete input paired with a popup listbox, aria-activedescendant tracking, and outside/Escape dismissal.",
    badge: Some("ARIA"),
    styled_code: "use adoreka_kit::ui::combobox;\nrsx! { combobox::Root::<String> { open: None, combobox::Input { placeholder: \"Search...\" } combobox::Popup { combobox::Item { index: 0, value: \"a\".into(), \"Alpha\" } } } }",
    headless_code: "// Omit AdorekaStyles for unstyled WAI-ARIA combobox.",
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
    styled_code: "use adoreka_kit::ui::command;\nrsx! { command::Root { on_select, command::Input {} command::List { command::Group { command::GroupLabel { \"Actions\" } command::Item { index: 0, value: \"run\".into(), \"Run\" } } } } }",
    headless_code: "// Works with zero CSS.",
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
    styled_code: "use adoreka_kit::ui::file_dropzone::*;\nrsx! { FileDropzone { accept: \".csv,.json\", files, on_files_selected, on_remove_file } }",
    headless_code: "// Native file input semantics with zero CSS.",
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

pub const FILTER_TOOLBAR_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Filter Toolbar",
    description: "Composable role=\"search\" landmark pairing a search input, primary pill filters, secondary category pills, and right-aligned clusters.",
    badge: Some("Search"),
    styled_code: "use adoreka_kit::ui::filter_toolbar::*;\nrsx! { FilterToolbar { query, primary_items, active_primary, category_items, active_category } }",
    headless_code: "// Works unstyled or with AdorekaStyles.",
    anatomy: "FilterToolbar { header, search, FilterPillGroup(primary), right_clusters, FilterPillGroup(category) }",
    parts: &[
        PartRow {
            name: "FilterToolbar",
            role: "search",
            desc: "Search landmark coordinating query and pill groups.",
        },
        PartRow {
            name: "FilterPillGroup",
            role: "group",
            desc: "Mutually exclusive aria-pressed pill buttons.",
        },
    ],
    props: &[
        PropRow {
            name: "primary_items / category_items",
            ty: "Vec<FilterPillOption>",
            default: "[]",
            desc: "Pill options with optional icons.",
        },
        PropRow {
            name: "on_query_change",
            ty: "Option<EventHandler<String>>",
            default: "None",
            desc: "Fired on search input.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-active",
        values: "present",
        target: "filter-pill",
        desc: "Active pill state.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "filter-pill",
        behavior: "Activates selected filter pill.",
    }],
    a11y_notes: "Uses role=\"search\", labelled pill groups, and aria-pressed toggle states.",
};

pub const LISTBOX_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Listbox",
    description: "Single- and multi-select listbox container supporting vertical and horizontal orientations with roving tabindex.",
    badge: Some("S / M"),
    styled_code: "use adoreka_kit::ui::listbox;\nrsx! { listbox::Root::<String> { multiple: true, listbox::Option { index: 0, value: \"a\".into(), \"Alpha\" } } }",
    headless_code: "// Zero CSS required.",
    anatomy: "listbox::Root<T> { multiple, horizontal, listbox::Option { index, value, disabled } }",
    parts: &[
        PartRow {
            name: "listbox::Root<T>",
            role: "listbox",
            desc: "Manages selection list and orientation.",
        },
        PartRow {
            name: "listbox::Option<T>",
            role: "option",
            desc: "Selectable option with roving focus.",
        },
    ],
    props: &[
        PropRow {
            name: "multiple",
            ty: "bool",
            default: "false",
            desc: "Enables multi-selection.",
        },
        PropRow {
            name: "horizontal",
            ty: "bool",
            default: "false",
            desc: "Switches ArrowLeft/Right navigation.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-orientation",
        values: "selected|unselected / vertical|horizontal",
        target: "listbox/option",
        desc: "State tokens.",
    }],
    keys: &[KeyRow {
        key: "Arrow keys / Home / End",
        scope: "listbox-option",
        behavior: "Moves roving focus.",
    }],
    a11y_notes: "Sets aria-multiselectable, aria-orientation, and aria-selected.",
};
