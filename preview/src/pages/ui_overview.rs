//! UI Pillar documentation & upstream Dioxus sync architecture.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

/// UI Pillar overview page.
#[component]
pub fn UiOverviewPage() -> Element {
    rsx! {
        section { id: "ui-pillar", class: "dx-doc-section",
            DocHeader {
                eyebrow: "UI Pillar · Phase 2 (v0.2)",
                title: "Headless & Styled UI Components",
                description: "Synced continuously with official Dioxus components in iamAhsanMalik/dioxus-ui and exposed cleanly under adoreka_kit::ui.",
            }
            Callout {
                kind: CalloutKind::Info,
                title: "Upstream Sync Strategy",
                "Keeping UI components in a dedicated repository (dioxus-ui -> adoreka-headless + adoreka-components) lets us pull upstream Dioxus component improvements cleanly without polluting adoreka-kit history."
            }
        }
    }
}
