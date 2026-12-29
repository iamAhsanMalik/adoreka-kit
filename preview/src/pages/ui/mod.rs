//! UI Pillar documentation pages (`preview/src/pages/ui/`).

pub mod actions;
mod api;
pub mod catalog;
pub mod data_display;
pub mod datetime;
pub mod doc_shell;
mod enterprise;
pub mod feedback;
mod forms;
pub mod layout;
pub mod media;
pub mod navigation;
pub mod overlays;
mod overview;
pub mod registry;
pub mod selection;
pub mod styled;
mod styled_css;

use dioxus::prelude::*;

pub use api::UiApiPage;
pub use doc_shell::ComponentDocPage;
pub use enterprise::UiEnterprisePage;
pub use forms::UiFormsPage;
pub use overview::UiOverviewPage;

/// Unified router dispatching overview, showcase, API index, and every per-component UI page.
#[component]
pub fn UiRouterPage(page: &'static str, on_navigate: EventHandler<&'static str>) -> Element {
    if let Some(entry) = registry::find_by_id(page) {
        return rsx! { ComponentDocPage { entry } };
    }
    match page {
        "ui-forms" => rsx! { UiFormsPage {} },
        "ui-enterprise" => rsx! { UiEnterprisePage {} },
        "ui-api" => rsx! { UiApiPage {} },
        _ => rsx! {
            UiOverviewPage {}
            catalog::UiCatalogSection { on_navigate }
        },
    }
}
