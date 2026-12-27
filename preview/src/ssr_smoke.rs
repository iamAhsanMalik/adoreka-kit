//! SSR smoke tests verifying major preview hub routes render without panicking.

use dioxus::prelude::*;

use crate::pages;

fn render_route(route: &'static str) -> String {
    dioxus_ssr::render_element(rsx! { RouteHost { route } })
}

#[component]
fn RouteHost(route: &'static str) -> Element {
    match route {
        "landing" => rsx! { pages::landing::LandingPage { on_navigate: move |_| {} } },
        "getting-started" => rsx! { pages::overview::OverviewPage {} },
        "feature-flags" => rsx! { pages::overview::FeatureFlagsPage {} },
        "architecture" => rsx! { pages::overview::ArchitecturePage {} },
        "charts-area" => rsx! { pages::charts_area::ChartsAreaPage {} },
        "charts-line" => rsx! { pages::charts_line::ChartsLinePage {} },
        "charts-bar" => rsx! { pages::charts_bar::ChartsBarPage {} },
        "charts-radial" => rsx! { pages::charts_radial::ChartsRadialPage {} },
        "charts-financial" => rsx! { pages::charts_financial::ChartsFinancialPage {} },
        "charts-world-map" => rsx! { pages::charts_world_map::ChartsWorldMapPage {} },
        "charts-studio" => rsx! { pages::charts_studio::ChartsStudioPage {} },
        "data-grid" => rsx! { pages::data_grid::DataGridPage {} },
        "showcase" => rsx! { pages::showcase::ShowcasePage {} },
        p if p.starts_with("ui-") => {
            rsx! { pages::ui::UiRouterPage { page: p, on_navigate: move |_| {} } }
        }
        other => panic!("unexpected SSR smoke test route: {other}"),
    }
}

#[test]
fn landing_and_overview_routes_render_ssr() {
    for route in ["landing", "getting-started", "feature-flags", "architecture"] {
        let html = render_route(route);
        assert_ne!(html, "", "route `{route}` rendered empty HTML");
    }
}

#[test]
fn charts_and_world_map_routes_render_ssr() {
    for route in [
        "charts-area",
        "charts-line",
        "charts-bar",
        "charts-radial",
        "charts-financial",
        "charts-world-map",
        "charts-studio",
    ] {
        let html = render_route(route);
        assert_ne!(html, "", "route `{route}` rendered empty HTML");
    }
}

#[test]
fn data_grid_and_showcase_routes_render_ssr() {
    for route in ["data-grid", "showcase"] {
        let html = render_route(route);
        assert_ne!(html, "", "route `{route}` rendered empty HTML");
    }
}

#[test]
fn representative_ui_routes_render_ssr() {
    for route in [
        "ui-overview",
        "ui-forms",
        "ui-enterprise",
        "ui-api",
        "ui-button",
        "ui-dialog",
        "ui-accordion",
        "ui-tabs",
    ] {
        let html = render_route(route);
        assert_ne!(html, "", "route `{route}` rendered empty HTML");
    }
}
