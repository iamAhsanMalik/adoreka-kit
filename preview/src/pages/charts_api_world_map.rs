//! Zero-live-chart API reference page: `world_map::*`.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::world_map_api::{
    WORLD_MAP_ANATOMY, WORLD_MAP_DATA_ATTRS, WORLD_MAP_METHODS, WORLD_MAP_PARTS,
    WORLD_MAP_ROOT_PROPS,
};
use crate::docs_components::DataAttrsTable;

/// Complete `world_map::*` API reference page (0 live maps).
#[component]
pub fn ChartsApiWorldMapPage() -> Element {
    rsx! {
        section { id: "wm-parts", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · API Reference",
                title: "world_map::* Reference",
                description: "Complete API reference for world_map::Root, Canvas, CountryCard, Legend, Tooltip, and use_world_map() camera controls.",
            }
            h2 { class: "dx-h2", "Anatomy & Parts" }
            CodeBlock { title: "Anatomy", code: WORLD_MAP_ANATOMY }
            PartsTable { rows: WORLD_MAP_PARTS }
        }

        section { id: "wm-root-props", class: "dx-doc-section",
            h2 { class: "dx-h2", "world_map::Root Props" }
            PropsTable { rows: WORLD_MAP_ROOT_PROPS }
        }

        section { id: "wm-attrs", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            DataAttrsTable { rows: WORLD_MAP_DATA_ATTRS }
        }

        section { id: "wm-context", class: "dx-doc-section",
            h2 { class: "dx-h2", "use_world_map() Methods" }
            PropsTable { rows: WORLD_MAP_METHODS }
        }
    }
}
