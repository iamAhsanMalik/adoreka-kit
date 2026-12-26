//! Data Grid Pillar specification & Phase 3 milestone tracker.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

/// Data Grid Pillar overview page.
#[component]
pub fn DataGridPage() -> Element {
    rsx! {
        section { id: "grid-pillar", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid Pillar · Phase 3 (v0.3)",
                title: "Virtualized Data Grid",
                description: "Pure-Rust virtualized table engine (adoreka-grid) engineered for 100K+ rows, multi-column sorting, filtering, pinned columns, and RFC-4180 CSV export.",
            }
            Callout {
                kind: CalloutKind::Tip,
                title: "Zero-Allocation Viewport Virtualization",
                "Only visible rows plus a tiny overscan buffer are mounted into the Dioxus VDOM, keeping scroll and sidebar collapse locked at 60fps."
            }
        }
    }
}
