//! Zero-live-chart API reference page: `chart::SyncGroup` & Context Hooks.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::tokens_a11y::CODE_SYNCGROUP;
use crate::charts_data::world_map_api::HOOKS_ROWS;

/// `SyncGroup` & Hooks API reference page (0 live charts).
#[component]
pub fn ChartsApiSyncPage() -> Element {
    rsx! {
        section { id: "sync-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · API Reference",
                title: "SyncGroup & Hooks",
                description: "Coordinate hover and keyboard focus across sibling charts with zero boilerplate using chart::SyncGroup and typed context hooks.",
            }
            p { class: "dx-p",
                "Wrap any number of chart::Root instances inside chart::SyncGroup {{ enabled: true, .. }}. Hovering or stepping with arrow keys highlights the matching category across every sibling chart."
            }
        }

        section { id: "sync-code", class: "dx-doc-section",
            h2 { class: "dx-h2", "Usage Example" }
            CodeBlock { title: "SyncGroup Example", code: CODE_SYNCGROUP }
        }

        section { id: "hooks-table", class: "dx-doc-section",
            h2 { class: "dx-h2", "Context Hooks & Export Helpers" }
            PartsTable { rows: HOOKS_ROWS }
        }
    }
}
