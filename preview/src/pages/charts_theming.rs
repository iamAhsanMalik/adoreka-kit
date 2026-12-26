//! Zero-live-chart guide page: Theming, CSS `@layer` Isolation & Custom Properties.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::chart_api::CHART_DATA_ATTRS;
use crate::charts_data::tokens_a11y::{CODE_THEMING, CSS_TOKENS};
use crate::charts_data::world_map_api::WORLD_MAP_DATA_ATTRS;
use crate::docs_components::{DataAttrsTable, TokensTable};

/// Theming & CSS Tokens documentation page (0 live charts).
#[component]
pub fn ChartsThemingPage() -> Element {
    rsx! {
        section { id: "headless-model", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Styling Guide",
                title: "Theming & CSS Tokens",
                description: "Every chart and WorldMap primitive is headless-first. Opt into `@layer adoreka.tokens, adoreka.components;` styling or target `data-*` hooks directly.",
            }
            p { class: "dx-p",
                "Zero runtime CSS-in-JS and zero `document::eval`. All opt-in styles use `--kit-*` tokens with solid fallbacks and `@supports` guards for Dioxus Blitz compatibility."
            }
            CodeBlock { title: "styles.css", code: CODE_THEMING }
        }

        section { id: "css-tokens", class: "dx-doc-section",
            h2 { class: "dx-h2", "CSS Custom Properties" }
            TokensTable { rows: CSS_TOKENS }
        }

        section { id: "data-attrs", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            p { class: "dx-p", "Chart primitives (`chart::*`) expose stable hooks for marks, legends, tooltips, and accessibility tables:" }
            DataAttrsTable { rows: CHART_DATA_ATTRS }
            p { class: "dx-p", "Geospatial primitives (`world_map::*`) expose hooks for countries, markers, labels, and legend scales:" }
            DataAttrsTable { rows: WORLD_MAP_DATA_ATTRS }
        }
    }
}
