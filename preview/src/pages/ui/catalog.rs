//! Searchable visual catalog of all dedicated UI component documentation pages.

use std::sync::OnceLock;

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use super::registry::{UI_CATEGORY_SLICES, UI_COMPONENT_GROUPS, total_registered};

static CATALOG_ITEMS: OnceLock<Vec<ShowcaseItem>> = OnceLock::new();

fn catalog_items() -> &'static [ShowcaseItem] {
    CATALOG_ITEMS.get_or_init(|| {
        UI_CATEGORY_SLICES
            .iter()
            .flat_map(|slice| slice.iter())
            .map(|entry| ShowcaseItem {
                id: entry.id,
                title: entry.label,
                category: entry.group,
                description: entry.summary,
                badge: entry.badge,
            })
            .collect()
    })
}

/// Interactive searchable grid linking directly to every dedicated component doc page.
#[component]
pub fn UiCatalogSection(on_navigate: EventHandler<&'static str>) -> Element {
    let count = total_registered();

    rsx! {
        section { id: "ui-catalog", class: "dx-doc-section",
            h2 { class: "dx-h2", "Component Documentation Catalog ({count})" }
            p { class: "dx-p",
                "Browse every documented UI primitive below. Each page includes a live Headless vs Styled playground, all supported variants/enums, compound anatomy, props, data attributes, and WCAG 2.2 AA keyboard notes."
            }
            ShowcaseGrid {
                categories: UI_COMPONENT_GROUPS,
                items: catalog_items(),
                search_placeholder: "Search 110 components…",
                on_select: on_navigate,
            }
        }
    }
}
