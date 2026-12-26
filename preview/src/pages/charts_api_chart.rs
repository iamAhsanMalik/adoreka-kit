//! Zero-live-chart API reference page: `chart::*` (all 16 `ChartKind`s).

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::chart_api::{
    CHART_ANATOMY, CHART_DATA_ATTRS, CHART_KINDS_TABLE, CHART_PARTS, CHART_ROOT_PROPS,
};
use crate::docs_components::DataAttrsTable;

/// Complete `chart::*` API reference page (0 live charts).
#[component]
pub fn ChartsApiChartPage() -> Element {
    rsx! {
        section { id: "chart-kinds", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · API Reference",
                title: "chart::* Reference",
                description: "Source-grounded reference for all 16 ChartKinds, compound anatomy, chart::Root props, and data attributes.",
            }
            h2 { class: "dx-h2", "All 16 ChartKinds" }
            PartsTable { rows: CHART_KINDS_TABLE }
        }

        section { id: "chart-parts", class: "dx-doc-section",
            h2 { class: "dx-h2", "Anatomy & Parts" }
            CodeBlock { title: "Anatomy", code: CHART_ANATOMY }
            PartsTable { rows: CHART_PARTS }
        }

        section { id: "chart-root-props", class: "dx-doc-section",
            h2 { class: "dx-h2", "chart::Root Props" }
            PropsTable { rows: CHART_ROOT_PROPS }
        }

        section { id: "chart-data-attrs", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            DataAttrsTable { rows: CHART_DATA_ATTRS }
        }
    }
}
