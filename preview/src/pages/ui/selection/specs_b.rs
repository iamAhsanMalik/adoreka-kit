//! Static API specs for Selection & Search (part 2: `search_field`, `select`, `tag_group`, `tag_input`).

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const SEARCH_FIELD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Search Field",
    description: "Composable search box supporting plain (no icon), icon start/end, built-in filter/scope start/end, Inline vs Attached scope styles, ScopeCombobox, Shortcut, Clear, Spinner, and grouped Dropdown suggestions.",
    badge: Some("All variants"),
    styled_code: "use adoreka_kit::ui::search_field::{self, FilterPosition, IconPosition, ScopeStyle};\nrsx! { search_field::Root { value: None, icon_position: IconPosition::Start, filter_position: FilterPosition::Start, scope_style: ScopeStyle::Attached, search_field::Control { search_field::Scope { \"Docs\" } search_field::Input { placeholder: \"Search...\" } search_field::Shortcut { \"⌘K\" } } } }",
    headless_code: "// Omit AdorekaStyles for raw role=\"combobox\" + role=\"listbox\" markup with zero CSS.",
    anatomy: "search_field::Root { Control { Scope {} | ScopeCombobox {} Input {} Spinner {} Clear {} Shortcut {} } Dropdown { Group { GroupLabel {} Option {} } Empty {} } }",
    parts: &[
        PartRow {
            name: "search_field::Root",
            role: "div",
            desc: "Provides query, open state, disabled signal, and placement data attributes.",
        },
        PartRow {
            name: "search_field::Control",
            role: "div",
            desc: "Flex row grouping input, optional icon, scope/filter, clear, spinner, and shortcut.",
        },
        PartRow {
            name: "search_field::Scope / ScopeCombobox",
            role: "span/div",
            desc: "Built-in static or interactive filter/scope slot placed Start or End.",
        },
        PartRow {
            name: "search_field::Input",
            role: "combobox",
            desc: "Native type=\"search\" input with aria-expanded and aria-controls.",
        },
        PartRow {
            name: "search_field::Clear / Spinner / Shortcut",
            role: "button/status/kbd",
            desc: "Clear query button, loading indicator, and keyboard shortcut hint.",
        },
        PartRow {
            name: "search_field::Dropdown / Group / GroupLabel / Option / Empty",
            role: "listbox/group/option",
            desc: "Grouped suggestion popup and empty state.",
        },
    ],
    props: &[
        PropRow {
            name: "value / default_value",
            ty: "ReadSignal<Option<String>> / String",
            default: "None / \"\"",
            desc: "Controlled or uncontrolled query text.",
        },
        PropRow {
            name: "icon_position",
            ty: "IconPosition",
            default: "Start",
            desc: "Places search icon token Start (left) or End (right).",
        },
        PropRow {
            name: "filter_position",
            ty: "FilterPosition",
            default: "Start",
            desc: "Places filter/scope slot Start (left) or End (right).",
        },
        PropRow {
            name: "scope_style",
            ty: "ScopeStyle",
            default: "Inline",
            desc: "Inline subtle pill or Attached segmented divider inside control.",
        },
        PropRow {
            name: "disabled",
            ty: "ReadSignal<bool>",
            default: "false",
            desc: "Disables input and clear action.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "IconPosition",
            ty: "enum",
            default: "Start",
            desc: "Start | End (omit icon child for plain search box)",
        },
        PropRow {
            name: "FilterPosition",
            ty: "enum",
            default: "Start",
            desc: "Start | End (omit Scope child for unfiltered search)",
        },
        PropRow { name: "ScopeStyle", ty: "enum", default: "Inline", desc: "Inline | Attached" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-icon-position",
            values: "start | end",
            target: "search-field",
            desc: "Icon placement token.",
        },
        DataAttrRow {
            attr: "data-filter-position",
            values: "start | end",
            target: "search-field",
            desc: "Filter placement token.",
        },
        DataAttrRow {
            attr: "data-scope-style",
            values: "inline | attached",
            target: "search-field",
            desc: "Scope presentation token.",
        },
        DataAttrRow {
            attr: "data-slot",
            values: "search-field | -control | -scope | -scope-combobox | -input | -clear | -spinner | -shortcut | -dropdown | -group | -group-label | -option | -empty",
            target: "all parts",
            desc: "13 stable styling slots.",
        },
    ],
    keys: &[
        KeyRow {
            key: "Focus / Input",
            scope: "search-field-input",
            behavior: "Opens suggestion listbox and updates query.",
        },
        KeyRow {
            key: "Enter / Space",
            scope: "search-field-clear",
            behavior: "Clears current query value.",
        },
    ],
    a11y_notes: "Input emits type=\"search\", role=\"combobox\", aria-expanded, and aria-controls linked to Dropdown (role=\"listbox\"). Spinner announces via role=\"status\". Clear button maintains min 2rem × 2rem target size (WCAG 2.5.8).",
};

pub const SELECT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Select",
    description: "Accessible single-select (Root) and multi-select (Multi) dropdown with option groups, indicators, typeahead, and Escape dismiss.",
    badge: Some("S / M"),
    styled_code: "use adoreka_kit::ui::select;\nrsx! { select::Root::<String> { open: None, select::Trigger { select::Value { placeholder: \"Pick\" } } select::Popup { select::Item { index: 0, value: \"a\".into(), \"Alpha\" } } } }",
    headless_code: "// Works identically without AdorekaStyles.",
    anatomy: "select::Root<T> | select::Multi<T> { Trigger { Value {} Icon {} } Popup { Group { GroupLabel {} Item { ItemIndicator {} } } } }",
    parts: &[
        PartRow {
            name: "select::Root<T> / Multi<T>",
            role: "div",
            desc: "Single or multi-selection state coordinator.",
        },
        PartRow {
            name: "select::Trigger / Value / Icon",
            role: "combobox",
            desc: "Trigger button with aria-haspopup=\"listbox\".",
        },
        PartRow {
            name: "select::Popup / Group / GroupLabel / Item / ItemIndicator",
            role: "listbox/group/option",
            desc: "Grouped options with typeahead.",
        },
    ],
    props: &[
        PropRow {
            name: "default_value",
            ty: "Option<T> / Vec<T>",
            default: "None / []",
            desc: "Initial selection for Root or Multi.",
        },
        PropRow {
            name: "disabled",
            ty: "ReadSignal<bool>",
            default: "false",
            desc: "Disables trigger and options.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-multiple",
        values: "open|closed / selected|unselected",
        target: "select/item",
        desc: "State attributes.",
    }],
    keys: &[KeyRow {
        key: "ArrowDown / ArrowUp / Typeahead / Escape",
        scope: "select",
        behavior: "Opens, navigates, filters, or closes popup.",
    }],
    a11y_notes: "Sets aria-haspopup=\"listbox\", aria-multiselectable, and roving tabindex on options.",
};

pub const TAG_GROUP_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Tag Group",
    description: "Accessible single- or multi-select tag list supporting roving Arrow navigation, Backspace/Delete removal, and explicit remove buttons.",
    badge: Some("Roving"),
    styled_code: "use adoreka_kit::ui::tag_group;\nrsx! { tag_group::Multi::<String> { tag_group::Label { \"Topics\" } tag_group::List { tag_group::Item { index: 0, value: \"Rust\".into(), \"Rust\" } } } }",
    headless_code: "// Unstyled listbox semantics.",
    anatomy: "tag_group::Root<T> | Multi<T> { Label {} List { Item { RemoveButton {} } Empty {} } }",
    parts: &[
        PartRow {
            name: "tag_group::Root / Multi",
            role: "div",
            desc: "Selection and removal context.",
        },
        PartRow {
            name: "tag_group::Label / List / Item / RemoveButton / Empty",
            role: "grid/row/gridcell/button",
            desc: "Accessible removable tag items.",
        },
    ],
    props: &[PropRow {
        name: "on_remove",
        ty: "Callback<T>",
        default: "noop",
        desc: "Fires on Backspace/Delete or button click.",
    }],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-state / data-multiple",
        values: "selected|unselected",
        target: "tag-group/item",
        desc: "Selection state.",
    }],
    keys: &[KeyRow {
        key: "Arrows / Backspace / Delete",
        scope: "tag-group-item",
        behavior: "Navigates or removes focused tag.",
    }],
    a11y_notes: "Links Label to List via aria-labelledby and gives RemoveButton an explicit aria-label.",
};

pub const TAG_INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Selection & Search · adoreka-headless",
    title: "Tag Input",
    description: "Interactive chip entry control supporting Enter/comma commit, case-insensitive duplicate gating, max_tags limit, and Backspace pop.",
    badge: Some("Chips"),
    styled_code: "use adoreka_kit::ui::tag_input::TagInput;\nrsx! { TagInput { tags, max_tags: Some(5), on_add, on_remove } }",
    headless_code: "// Zero CSS required.",
    anatomy: "TagInput { tags, placeholder, disabled, max_tags, allow_duplicates, on_add, on_remove }",
    parts: &[PartRow {
        name: "TagInput",
        role: "ul/input",
        desc: "Tag chip list and text entry control.",
    }],
    props: &[
        PropRow {
            name: "max_tags",
            ty: "Option<usize>",
            default: "None",
            desc: "Disables input once limit reached.",
        },
        PropRow {
            name: "allow_duplicates",
            ty: "bool",
            default: "false",
            desc: "Permits duplicate chips when true.",
        },
    ],
    variants_info: &[],
    data_attrs: &[DataAttrRow {
        attr: "data-limit-reached / data-disabled",
        values: "present",
        target: "tag-input",
        desc: "Validation state flags.",
    }],
    keys: &[
        KeyRow {
            key: "Enter / Comma",
            scope: "tag-input-control",
            behavior: "Validates and appends draft tag.",
        },
        KeyRow { key: "Backspace", scope: "empty input", behavior: "Removes the last tag chip." },
    ],
    a11y_notes: "Each chip remove button carries a descriptive aria-label naming the tag.",
};
