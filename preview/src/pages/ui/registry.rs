//! Central static registry of all dedicated per-component UI documentation pages.

use super::actions::ACTIONS_ENTRIES;
use super::datetime::DATETIME_ENTRIES;
use super::doc_shell::UiComponentEntry;
use super::feedback::FEEDBACK_ENTRIES;
use super::layout::LAYOUT_ENTRIES;
use super::navigation::NAVIGATION_ENTRIES;
use super::overlays::OVERLAYS_ENTRIES;
use super::selection::SELECTION_ENTRIES;
use super::styled::STYLED_ENTRIES;

/// All category slice lists exposed to navigation, routing, catalog, and coverage tests.
pub const UI_CATEGORY_SLICES: &[&[UiComponentEntry]] = &[
    STYLED_ENTRIES,
    ACTIONS_ENTRIES,
    SELECTION_ENTRIES,
    DATETIME_ENTRIES,
    OVERLAYS_ENTRIES,
    NAVIGATION_ENTRIES,
    LAYOUT_ENTRIES,
    FEEDBACK_ENTRIES,
];

/// Ordered list of catalog/sidebar component groups.
pub const UI_COMPONENT_GROUPS: &[&str] = &[
    "Styled Primitives",
    "Actions & Forms",
    "Selection & Search",
    "Date, Time & Color",
    "Overlays & Dialogs",
    "Navigation & Menus",
    "Layout & Shell",
    "Feedback & Status",
];

/// Looks up a component documentation entry by internal page id (e.g. `"ui-button"`).
pub fn find_by_id(id: &str) -> Option<&'static UiComponentEntry> {
    UI_CATEGORY_SLICES.iter().flat_map(|slice| slice.iter()).find(|e| e.id == id)
}

/// Looks up a component documentation entry by normalized URL hash (e.g. `"ui/button"`).
pub fn find_by_hash(normalized_hash: &str) -> Option<&'static UiComponentEntry> {
    let target = format!("/{normalized_hash}");
    UI_CATEGORY_SLICES.iter().flat_map(|slice| slice.iter()).find(|e| e.hash == target)
}

/// Total number of registered dedicated per-component UI documentation pages.
pub fn total_registered() -> usize {
    UI_CATEGORY_SLICES.iter().map(|s| s.len()).sum()
}
