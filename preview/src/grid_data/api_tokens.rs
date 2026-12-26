//! Data attributes, CSS tokens, and keyboard shortcut tables for the Data Grid docs hub.

use crate::charts_data::{DataAttrRow, KeyRow, TokenRow};

/// Semantic `data-*` attributes emitted by `adoreka-grid`.
pub const GRID_DATA_ATTRS: &[DataAttrRow] = &[
    DataAttrRow {
        attr: "data-slot",
        values: "data-grid-*",
        target: "all parts",
        desc: "Stable styling and testing hook for every compound part.",
    },
    DataAttrRow {
        attr: "data-density",
        values: "compact | comfortable | spacious",
        target: "Root",
        desc: "Controls row padding and vertical rhythm tokens.",
    },
    DataAttrRow {
        attr: "data-sortable",
        values: "\"true\"",
        target: "HeaderCell",
        desc: "Present when a column supports click/keyboard sorting.",
    },
    DataAttrRow {
        attr: "data-sort",
        values: "asc | desc",
        target: "HeaderCell",
        desc: "Active sort direction for primary or secondary sort columns.",
    },
    DataAttrRow {
        attr: "data-selected",
        values: "\"true\"",
        target: "Row",
        desc: "Present when the row ID is in the selection set.",
    },
    DataAttrRow {
        attr: "data-pinned",
        values: "\"left\"",
        target: "HeaderCell / Cell",
        desc: "Marks pinned sticky-left columns (with @supports fallback).",
    },
    DataAttrRow {
        attr: "data-align",
        values: "left | center | right",
        target: "HeaderCell / Cell",
        desc: "Applies horizontal alignment and tabular-nums on right.",
    },
    DataAttrRow {
        attr: "data-editing",
        values: "\"true\"",
        target: "EditableCell",
        desc: "Present while the inline editor input is active.",
    },
    DataAttrRow {
        attr: "data-kbd-focus",
        values: "\"true\"",
        target: "Cell / EditableCell",
        desc: "Indicates active cell during keyboard roving navigation.",
    },
    DataAttrRow {
        attr: "data-collapsed",
        values: "\"true\"",
        target: "GroupHeader",
        desc: "Present when a collapsible group header is collapsed.",
    },
    DataAttrRow {
        attr: "data-virtual-start",
        values: "usize",
        target: "VirtualBody",
        desc: "First rendered row index inside the current virtual window.",
    },
    DataAttrRow {
        attr: "data-virtual-end",
        values: "usize",
        target: "VirtualBody",
        desc: "Exclusive end row index inside the current virtual window.",
    },
];

/// Canonical CSS tokens for opt-in `adoreka-grid` styling.
pub const GRID_CSS_TOKENS: &[TokenRow] = &[
    TokenRow {
        token: "--grid-bg",
        dark: "#111113",
        light: "#ffffff",
        usage: "Primary grid surface background.",
    },
    TokenRow {
        token: "--grid-surface-subtle",
        dark: "#18181b",
        light: "#f7f7f8",
        usage: "Header, footer, and group header surface.",
    },
    TokenRow {
        token: "--grid-surface-hover",
        dark: "#27272a",
        light: "#f0f0f2",
        usage: "Row hover highlight background.",
    },
    TokenRow {
        token: "--grid-surface-selected",
        dark: "#2e2e33",
        light: "#e4e4e7",
        usage: "Selected row background.",
    },
    TokenRow {
        token: "--grid-border",
        dark: "#27272a",
        light: "#e4e4e7",
        usage: "Hairline row, toolbar, and frame borders.",
    },
    TokenRow {
        token: "--grid-fg",
        dark: "#fafafa",
        light: "#18181b",
        usage: "Primary cell and control text color.",
    },
    TokenRow {
        token: "--grid-fg-muted",
        dark: "#a1a1aa",
        light: "#52525b",
        usage: "Header labels, counts, and empty states.",
    },
    TokenRow {
        token: "--grid-focus",
        dark: "#fafafa",
        light: "#18181b",
        usage: "Keyboard :focus-visible ring color.",
    },
];

/// Keyboard navigation shortcuts for WAI-ARIA grid compliance.
pub const GRID_KEYS: &[KeyRow] = &[
    KeyRow {
        key: "ArrowDown / Up",
        scope: "Table",
        behavior: "Moves roving cell focus to the next or previous visible row.",
    },
    KeyRow {
        key: "ArrowLeft / Right",
        scope: "Table",
        behavior: "Moves roving cell focus across visible columns.",
    },
    KeyRow {
        key: "Home / End",
        scope: "Table",
        behavior: "Jumps focus to the first or last cell of the current row.",
    },
    KeyRow {
        key: "Space",
        scope: "Table / HeaderCell / GroupHeader",
        behavior: "Toggles row selection, cycles column sort, or collapses a group.",
    },
    KeyRow {
        key: "Enter",
        scope: "HeaderCell / EditableCell / GroupHeader",
        behavior: "Cycles sort, opens inline cell editor, commits edits, or toggles group.",
    },
    KeyRow {
        key: "Escape",
        scope: "EditableCell",
        behavior: "Cancels inline editing without committing changes.",
    },
    KeyRow {
        key: "Shift + Click / Enter",
        scope: "HeaderCell",
        behavior: "Appends or cycles a secondary multi-column sort clause.",
    },
];
