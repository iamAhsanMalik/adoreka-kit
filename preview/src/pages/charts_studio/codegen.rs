//! Generates copy-ready Dioxus 0.8 `adoreka_kit` RSX snippets for Data Studio.

use adoreka_kit::prelude::*;

use super::infer::StudioMode;

/// Generates a clean `rsx!` snippet reflecting the active Studio configuration.
pub fn generate_snippet(
    mode: StudioMode,
    kind: ChartKind,
    curve: CurveKind,
    renderer: RendererMode,
    scale: ChoroplethScale,
) -> String {
    match mode {
        StudioMode::WorldMapChoropleth => format!(
            "use adoreka_kit::prelude::*;\n\nrsx! {{\n    world_map::Root {{\n        initial_projection: MapProjection::Globe,\n        auto_rotate: false,\n        choropleth_scale: ChoroplethScale::{scale:?},\n        country_values,\n        world_map::Controls {{}}\n        world_map::Canvas {{}}\n        world_map::CountryCard {{ placement: InspectorPlacement::TopRight }}\n        world_map::Legend {{}}\n        world_map::Tooltip {{}}\n    }}\n}}"
        ),
        StudioMode::WorldMapMarkers => "use adoreka_kit::prelude::*;\n\nrsx! {\n    world_map::Root {\n        initial_projection: MapProjection::Globe,\n        auto_rotate: false,\n        markers,\n        world_map::Controls {}\n        world_map::Canvas {}\n        world_map::Tooltip {}\n    }\n}".to_owned(),
        StudioMode::Chart => format!(
            "use adoreka_kit::prelude::*;\n\nrsx! {{\n    chart::Root {{\n        kind: ChartKind::{kind:?},\n        curve: CurveKind::{curve:?},\n        renderer: RendererMode::{renderer:?},\n        series,\n        chart::Header {{\n            chart::Title {{ \"Studio Preview\" }}\n            chart::Legend {{}}\n        }}\n        chart::Canvas {{}}\n        chart::Tooltip {{}}\n    }}\n}}"
        ),
    }
}
