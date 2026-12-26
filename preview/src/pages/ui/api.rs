//! UI Pillar Page 4: Reference catalog for all 105 headless primitives, tokens, and A11y.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::docs_components::{KeyTable, TokensTable};
use crate::ui_data::catalog::{UI_CSS_TOKENS, UI_KEYS, UI_PRIMITIVE_FAMILIES};

/// Reference page summarizing every primitive family, `--kit-*` token, and keyboard contract.
#[component]
pub fn UiApiPage() -> Element {
    rsx! {
        section { id: "ui-api-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "UI Pillar · Reference",
                title: "105-Primitive API & Accessibility",
                description: "Complete family index for adoreka_kit::ui (adoreka-headless) and opt-in layered tokens for adoreka_kit::styled (adoreka-components).",
            }
        }

        section { id: "ui-families", class: "dx-doc-section",
            h2 { class: "dx-h2", "All 105 Headless Primitive Families" }
            p { class: "dx-p",
                "Every primitive lives in its own vertical-slice module with zero CSS opinions, semantic roles, data-* state hooks, and zero document::eval."
            }
            PartsTable { rows: UI_PRIMITIVE_FAMILIES }
        }

        section { id: "ui-tokens", class: "dx-doc-section",
            h2 { class: "dx-h2", "Opt-In CSS Tokens (@layer adoreka.tokens)" }
            TokensTable { rows: UI_CSS_TOKENS }
        }

        section { id: "ui-keys", class: "dx-doc-section",
            h2 { class: "dx-h2", "Keyboard & WAI-ARIA Contract" }
            KeyTable { rows: UI_KEYS }
            Callout {
                kind: CalloutKind::Info,
                title: "Dioxus Blitz & Zero !important Guarantee",
                "All opt-in styles live inside `@layer adoreka.tokens, adoreka.components;` with zero `!important` rules and `@supports` guards around `backdrop-filter:` so downstream apps can override tokens freely."
            }
        }
    }
}
