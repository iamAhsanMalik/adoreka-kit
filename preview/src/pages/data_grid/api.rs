//! Data Grid Page 3: Zero-live-grid API reference for all 21 compound parts, props, and ARIA.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::docs_components::{DataAttrsTable, KeyTable, TokensTable};
use crate::grid_data::snippets::GRID_ANATOMY_SNIPPET;
use crate::grid_data::{GRID_CSS_TOKENS, GRID_DATA_ATTRS, GRID_KEYS, GRID_PARTS, GRID_PROPS};

/// API reference page documenting every Data Grid part, prop, data attribute, CSS token, and key shortcut.
#[component]
pub fn DataGridApiPage() -> Element {
    rsx! {
        section { id: "grid-api-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Data Grid · Reference",
                title: "Compound Parts, Props & ARIA",
                description: "Complete API reference for adoreka_kit::data_grid — 21 composable RSX parts, Spinner, CSS tokens, semantic data-* hooks, and WAI-ARIA keyboard shortcuts.",
            }
        }

        section { id: "grid-anatomy", class: "dx-doc-section",
            h2 { class: "dx-h2", "Anatomy & 21 Compound Parts" }
            p { class: "dx-p",
                "Use DataGrid<T> for batteries-included composition, or assemble individual parts inside Root to customize toolbars, group headers, virtualized viewports, and footers."
            }
            CodeBlock { title: "Anatomy", code: GRID_ANATOMY_SNIPPET }
            PartsTable { rows: GRID_PARTS }
        }

        section { id: "grid-props", class: "dx-doc-section",
            h2 { class: "dx-h2", "Props Reference" }
            PropsTable { rows: GRID_PROPS }
        }

        section { id: "grid-attrs", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            DataAttrsTable { rows: GRID_DATA_ATTRS }
        }

        section { id: "grid-tokens", class: "dx-doc-section",
            h2 { class: "dx-h2", "CSS Variables" }
            TokensTable { rows: GRID_CSS_TOKENS }
        }

        section { id: "grid-keys", class: "dx-doc-section",
            h2 { class: "dx-h2", "Keyboard Shortcuts" }
            KeyTable { rows: GRID_KEYS }
        }
    }
}
