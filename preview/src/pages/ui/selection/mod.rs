//! Dedicated per-component documentation pages for all 9 Selection & Search primitives.

mod demos;
mod search_field_demo;
mod specs_a;
mod specs_a2;
mod specs_b;
mod specs_b2;

use super::doc_shell::UiComponentEntry;

/// Registry entries for all 9 Selection & Search primitives in `adoreka-headless`.
pub const SELECTION_ENTRIES: &[UiComponentEntry] = &[
    UiComponentEntry {
        id: "ui-search-field",
        hash: "/ui/search-field",
        label: "Search Field",
        group: "Selection & Search",
        badge: Some("All variants"),
        summary: "Plain, icon start/end, filter start/end, inline/attached scope, dropdown & spinner.",
        spec: &specs_b::SEARCH_FIELD_SPEC,
        render: search_field_demo::render_search_field,
    },
    UiComponentEntry {
        id: "ui-combobox",
        hash: "/ui/combobox",
        label: "Combobox",
        group: "Selection & Search",
        badge: Some("ARIA"),
        summary: "Searchable combobox with aria-activedescendant, popup listbox, and empty state.",
        spec: &specs_a::COMBOBOX_SPEC,
        render: demos::render_combobox,
    },
    UiComponentEntry {
        id: "ui-command",
        hash: "/ui/command",
        label: "Command",
        group: "Selection & Search",
        badge: Some("Filter"),
        summary: "Inline command listbox with grouped actions, keyboard selection, and separators.",
        spec: &specs_a::COMMAND_SPEC,
        render: demos::render_command,
    },
    UiComponentEntry {
        id: "ui-file-dropzone",
        hash: "/ui/file-dropzone",
        label: "File Dropzone",
        group: "Selection & Search",
        badge: Some("Upload"),
        summary: "Accessible drag-and-drop picker with queued, uploading, uploaded, and error states.",
        spec: &specs_a::FILE_DROPZONE_SPEC,
        render: demos::render_file_dropzone,
    },
    UiComponentEntry {
        id: "ui-filter-toolbar",
        hash: "/ui/filter-toolbar",
        label: "Filter Toolbar",
        group: "Selection & Search",
        badge: Some("Search"),
        summary: "Composable search landmark combining input, primary pills, and category groups.",
        spec: &specs_a2::FILTER_TOOLBAR_SPEC,
        render: demos::render_filter_toolbar,
    },
    UiComponentEntry {
        id: "ui-listbox",
        hash: "/ui/listbox",
        label: "Listbox",
        group: "Selection & Search",
        badge: Some("S / M"),
        summary: "Single- and multi-select listbox with vertical or horizontal roving tabindex.",
        spec: &specs_a2::LISTBOX_SPEC,
        render: demos::render_listbox,
    },
    UiComponentEntry {
        id: "ui-select",
        hash: "/ui/select",
        label: "Select",
        group: "Selection & Search",
        badge: Some("S / M"),
        summary: "Single- and multi-select dropdown with groups, indicators, and typeahead.",
        spec: &specs_b2::SELECT_SPEC,
        render: demos::render_select,
    },
    UiComponentEntry {
        id: "ui-tag-group",
        hash: "/ui/tag-group",
        label: "Tag Group",
        group: "Selection & Search",
        badge: Some("Roving"),
        summary: "Single/multi selectable tag list with Delete/Backspace removal and remove buttons.",
        spec: &specs_b2::TAG_GROUP_SPEC,
        render: demos::render_tag_group,
    },
    UiComponentEntry {
        id: "ui-tag-input",
        hash: "/ui/tag-input",
        label: "Tag Input",
        group: "Selection & Search",
        badge: Some("Chips"),
        summary: "Enter/comma chip entry with duplicate gating, max_tags limit, and Backspace pop.",
        spec: &specs_b2::TAG_INPUT_SPEC,
        render: demos::render_tag_input,
    },
];
