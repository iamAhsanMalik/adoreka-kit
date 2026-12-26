//! Modular Charts Page 6: 177-Country 3D Globe / 2D Flat `WorldMap` (1 live map stage).

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const WORLD_MAP_STYLED_CODE: &str = r#"div { class: "adoreka-styled",
    world_map::Root {
        initial_projection: MapProjection::Globe,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::CountryCard { placement: InspectorPlacement::TopRight }
        world_map::Legend {}
        world_map::Tooltip {}
    }
}"#;

const WORLD_MAP_HEADLESS_CODE: &str = r"world_map::Root {
    initial_projection: MapProjection::Globe,
    world_map::Controls {}
    world_map::Canvas {}
    world_map::CountryCard { placement: InspectorPlacement::TopRight }
    world_map::Legend {}
    world_map::Tooltip {}
}";

/// 3D Globe & 2D Flat `WorldMap` documentation page.
#[component]
pub fn ChartsWorldMapPage() -> Element {
    let mut flat = use_signal(|| false);
    let mut styled = use_signal(|| true);
    let is_flat = *flat.read();
    let is_styled = *styled.read();

    rsx! {
        section { id: "world-map-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Geospatial",
                title: "177-Country 3D WorldMap",
                description: "Pure-Rust Natural Earth 1:110m geospatial engine with 3D Orthographic Globe & 2D Flat projections, hemisphere culling, and geodesic routes.",
            }
        }

        section { id: "world-map-live", class: "dx-doc-section",
            PreviewWindow {
                title: "WorldMap Stage",
                code: WORLD_MAP_STYLED_CODE,
                headless_code: Some(WORLD_MAP_HEADLESS_CODE),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Projection"),
                        DemoControlButton {
                            active: !is_flat,
                            on_click: move |()| flat.set(false),
                            label: "3D Globe",
                        }
                        DemoControlButton {
                            active: is_flat,
                            on_click: move |()| flat.set(true),
                            label: "2D Flat",
                        }
                    }
                }),
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    world_map::Root {
                        key: if is_flat { "map-flat" } else { "map-globe" },
                        initial_projection: if is_flat { MapProjection::Flat } else { MapProjection::Globe },
                        world_map::Controls {}
                        world_map::Canvas {}
                        world_map::CountryCard { placement: InspectorPlacement::TopRight }
                        world_map::Legend {}
                        world_map::Tooltip {}
                    }
                }
            }
        }
    }
}
