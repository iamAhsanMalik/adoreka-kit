//! Dynamic navigation builders for the UI pillar's per-component documentation pages.

use std::sync::OnceLock;

use dx_docs_kit::prelude::*;

use crate::pages::ui::registry;

static UI_GROUPS: OnceLock<Vec<&'static str>> = OnceLock::new();
static UI_ITEMS: OnceLock<Vec<NavEntry>> = OnceLock::new();
static UI_ACTIVE_IDS: OnceLock<Vec<&'static str>> = OnceLock::new();

const BASE_UI_GROUPS: &[&str] = &["Interactive Demos", "Reference"];
const BASE_UI_ACTIVE_IDS: &[&str] = &["ui-overview", "ui-forms", "ui-enterprise", "ui-api"];

const BASE_UI_NAV: &[NavEntry] = &[
    NavEntry {
        id: "ui-overview",
        label: "Core Controls",
        group: "Interactive Demos",
        badge: Some("Live"),
    },
    NavEntry {
        id: "ui-forms",
        label: "Forms & Filters",
        group: "Interactive Demos",
        badge: Some("Live"),
    },
    NavEntry {
        id: "ui-enterprise",
        label: "Enterprise & Shell",
        group: "Interactive Demos",
        badge: Some("28"),
    },
    NavEntry {
        id: "ui-api",
        label: "105-Primitive API & A11y",
        group: "Reference",
        badge: Some("105"),
    },
];

/// Returns sidebar groups for the UI package including all registered component categories.
pub fn ui_nav_groups() -> &'static [&'static str] {
    UI_GROUPS
        .get_or_init(|| {
            let mut groups = BASE_UI_GROUPS.to_vec();
            groups.extend_from_slice(registry::UI_COMPONENT_GROUPS);
            groups
        })
        .as_slice()
}

/// Returns sidebar entries for the UI package including every registered component page.
pub fn ui_nav_items() -> &'static [NavEntry] {
    UI_ITEMS
        .get_or_init(|| {
            let mut items = BASE_UI_NAV.to_vec();
            for slice in registry::UI_CATEGORY_SLICES {
                for entry in *slice {
                    items.push(NavEntry {
                        id: entry.id,
                        label: entry.label,
                        group: entry.group,
                        badge: entry.badge,
                    });
                }
            }
            items
        })
        .as_slice()
}

/// Returns every page id that should highlight the top-bar `UI` navigation link.
pub fn ui_active_ids() -> &'static [&'static str] {
    UI_ACTIVE_IDS
        .get_or_init(|| {
            let mut ids = BASE_UI_ACTIVE_IDS.to_vec();
            for slice in registry::UI_CATEGORY_SLICES {
                for entry in *slice {
                    ids.push(entry.id);
                }
            }
            ids
        })
        .as_slice()
}
