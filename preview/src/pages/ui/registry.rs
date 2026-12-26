//! Central static registry of all dedicated per-component UI documentation pages.

use super::actions::ACTIONS_ENTRIES;
use super::data_display::DATA_DISPLAY_ENTRIES;
use super::datetime::DATETIME_ENTRIES;
use super::doc_shell::UiComponentEntry;
use super::feedback::FEEDBACK_ENTRIES;
use super::layout::LAYOUT_ENTRIES;
use super::media::MEDIA_ENTRIES;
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
    DATA_DISPLAY_ENTRIES,
    MEDIA_ENTRIES,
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
    "Data Display",
    "Media & Workspace",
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::PathBuf;

    use super::*;
    use crate::routing::{hash_for_page, route_from_hash};

    const STYLED_WRAPPERS: &[&str] = &["button", "badge", "card", "input", "theme-styled"];

    #[test]
    fn all_headless_primitives_and_styled_wrappers_have_complete_docs() {
        let primitives_mod = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../crates/ui/adoreka-headless/src/primitives/mod.rs");
        let source = std::fs::read_to_string(&primitives_mod)
            .expect("primitives/mod.rs must be readable for coverage verification");

        let mut expected: HashSet<String> = source
            .lines()
            .filter_map(|line| line.trim().strip_prefix("pub mod "))
            .filter_map(|rest| rest.strip_suffix(';'))
            .map(|module| module.replace('_', "-"))
            .collect();
        assert_eq!(expected.len(), 105, "expected 105 headless primitive modules");

        for wrapper in STYLED_WRAPPERS {
            expected.insert((*wrapper).to_owned());
        }
        assert_eq!(expected.len(), 110);
        assert_eq!(total_registered(), expected.len());

        let mut seen_ids = HashSet::new();
        let mut seen_hashes = HashSet::new();
        let mut documented = HashSet::new();

        for entry in UI_CATEGORY_SLICES.iter().flat_map(|s| s.iter()) {
            assert!(seen_ids.insert(entry.id), "duplicate id: {}", entry.id);
            assert!(seen_hashes.insert(entry.hash), "duplicate hash: {}", entry.hash);
            assert!(
                UI_COMPONENT_GROUPS.contains(&entry.group),
                "unknown group {} on {}",
                entry.group,
                entry.id
            );

            let slug = entry
                .hash
                .strip_prefix("/ui/")
                .unwrap_or_else(|| panic!("hash must start with /ui/: {}", entry.hash));
            documented.insert(slug.to_owned());

            assert_eq!(route_from_hash(Some(entry.hash)), entry.id, "hash->id mismatch");
            assert_eq!(hash_for_page(entry.id), entry.hash, "id->hash mismatch");

            let spec = entry.spec;
            assert!(!spec.title.trim().is_empty(), "empty title on {}", entry.id);
            assert!(!spec.description.trim().is_empty(), "empty description on {}", entry.id);
            assert!(!spec.styled_code.trim().is_empty(), "empty styled_code on {}", entry.id);
            assert!(!spec.headless_code.trim().is_empty(), "empty headless_code on {}", entry.id);
            assert!(!spec.anatomy.trim().is_empty(), "empty anatomy on {}", entry.id);
            assert!(!spec.parts.is_empty(), "empty parts on {}", entry.id);
            assert!(!spec.data_attrs.is_empty(), "empty data_attrs on {}", entry.id);
        }

        let missing: Vec<_> = expected.difference(&documented).collect();
        let extra: Vec<_> = documented.difference(&expected).collect();
        assert!(missing.is_empty(), "undocumented UI components: {missing:?}");
        assert!(extra.is_empty(), "unexpected UI doc entries: {extra:?}");
    }
}
