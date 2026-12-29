//! Unified `adoreka-kit` documentation hub powered by `dx-docs-kit`.

mod charts_data;
mod docs_components;
mod grid_data;
mod i18n;
mod nav;
mod pages;
mod routing;
mod toc;
mod ui_data;
mod versions;

use std::sync::OnceLock;

use dioxus::prelude::*;
use dx_docs_kit::browser;
use dx_docs_kit::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.svg");
const CHARTS_CSS: Asset = asset!("/assets/adoreka-charts.css");
const GRID_CSS: Asset = asset!("/assets/adoreka-grid.css");
const LANDING_CSS: Asset = asset!("/assets/landing.css");
const UI_PREVIEW_CSS: Asset = asset!("/assets/adoreka-ui-preview.css");
static FAVICON_HREF: OnceLock<String> = OnceLock::new();

const FOOTER_COLUMNS: &[FooterColumn] = &[
    FooterColumn {
        title: "Pillars",
        links: &[
            FooterLink { label: "Charts & Analytics", href: None, page_id: Some("charts-area") },
            FooterLink { label: "3D WorldMap", href: None, page_id: Some("charts-world-map") },
            FooterLink { label: "UI Components", href: None, page_id: Some("ui-overview") },
            FooterLink { label: "Data Grid", href: None, page_id: Some("data-grid") },
        ],
    },
    FooterColumn {
        title: "Documentation",
        links: &[
            FooterLink { label: "Getting Started", href: None, page_id: Some("getting-started") },
            FooterLink { label: "Feature Flags", href: None, page_id: Some("feature-flags") },
            FooterLink { label: "Architecture", href: None, page_id: Some("architecture") },
            FooterLink { label: "SaaS Showcase", href: None, page_id: Some("showcase") },
        ],
    },
    FooterColumn {
        title: "Community",
        links: &[
            FooterLink {
                label: "GitHub",
                href: Some("https://github.com/iamAhsanMalik/adoreka-kit"),
                page_id: None,
            },
            FooterLink {
                label: "llms.txt",
                href: Some("https://iamahsanmalik.github.io/adoreka-kit/llms.txt"),
                page_id: None,
            },
            FooterLink {
                label: "llms-full.txt",
                href: Some("https://iamahsanmalik.github.io/adoreka-kit/llms-full.txt"),
                page_id: None,
            },
            FooterLink {
                label: "Sponsor",
                href: Some("https://github.com/sponsors/iamAhsanMalik"),
                page_id: None,
            },
        ],
    },
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_page =
        use_signal(|| routing::route_from_hash(browser::read_hash_route().as_deref()));
    let mut active_locale = use_signal(|| "en");
    let mut active_version = use_signal(|| versions::DEFAULT_VERSION);

    let _hash_guard = use_hook(move || {
        browser::register_hash_listener(move |hash| {
            active_page.set(routing::route_from_hash(hash.as_deref()));
        })
    });

    use_effect(move || {
        let current = *active_page.read();
        browser::write_hash_route(routing::hash_for_page(current), "landing");
    });

    let page = *active_page.read();
    let locale = *active_locale.read();
    let version = *active_version.read();
    let active_pkg = nav::package_for_page(page);
    let is_landing = page == "landing";
    let (title, description) = routing::seo_for_page(page);
    let favicon_href = FAVICON_HREF.get_or_init(|| FAVICON.to_string()).as_str();

    rsx! {
        document::Stylesheet { href: CHARTS_CSS }
        document::Stylesheet { href: GRID_CSS }
        document::Stylesheet { href: LANDING_CSS }
        document::Stylesheet { href: UI_PREVIEW_CSS }
        DocsShell {
            brand_name: "Adoreka Kit",
            logo: Some(rsx! { AdorekaLogo {} }),
            version,
            versions: versions::VERSIONS,
            active_version: Some(version),
            on_version_change: Some(EventHandler::new(move |v: &'static str| {
                active_version.set(v);
            })),
            layout_mode: if is_landing { ShellMode::Landing } else { ShellMode::Docs },
            page_title: Some(title),
            meta_description: Some(description),
            favicon_href: Some(favicon_href),
            github_url: "https://github.com/iamAhsanMalik/adoreka-kit",
            quick_install: quick_install_for(active_pkg),
            top_nav: nav::top_nav(),
            packages: nav::PACKAGES,
            active_package: Some(active_pkg),
            on_package_change: Some(EventHandler::new(move |pkg: &'static str| {
                active_page.set(nav::default_page_for_package(pkg));
            })),
            locales: i18n::LOCALES,
            active_locale: Some(locale),
            on_locale_change: Some(EventHandler::new(move |code: &'static str| {
                active_locale.set(code);
            })),
            labels: Some(i18n::shell_labels_for(locale)),
            nav_groups: nav::nav_groups_for(active_pkg),
            nav_items: nav::nav_items_for(active_pkg),
            nav_icons: nav::nav_icons(),
            active_id: page,
            on_select: move |id| active_page.set(id),
            toc_items: toc::toc_for(page),
            snapshot_stats: nav::SNAPSHOT_STATS,
            rail_promo: Some(nav::SPONSOR_PROMO),
            llms_txt_url: Some("https://iamahsanmalik.github.io/adoreka-kit/llms.txt"),
            footer: is_landing.then(|| rsx! {
                SiteFooter { on_navigate: move |id| active_page.set(id) }
            }),

            match page {
                "landing" => rsx! { pages::landing::LandingPage { on_navigate: move |id| active_page.set(id) } },
                "feature-flags" => rsx! { pages::overview::FeatureFlagsPage {} },
                "architecture" => rsx! { pages::overview::ArchitecturePage {} },
                "charts-area" => rsx! { pages::charts_area::ChartsAreaPage {} },
                "charts-line" => rsx! { pages::charts_line::ChartsLinePage {} },
                "charts-bar" => rsx! { pages::charts_bar::ChartsBarPage {} },
                "charts-radial" => rsx! { pages::charts_radial::ChartsRadialPage {} },
                "charts-financial" => rsx! { pages::charts_financial::ChartsFinancialPage {} },
                "charts-world-map" => rsx! { pages::charts_world_map::ChartsWorldMapPage {} },
                "charts-studio" => rsx! { pages::charts_studio::ChartsStudioPage {} },
                "charts-enterprise-lab" => rsx! { pages::charts_enterprise_lab::ChartsEnterpriseLabPage {} },
                "charts-perf-lab" => rsx! { pages::charts_perf_lab::ChartsPerfLabPage {} },
                "charts-theming" => rsx! { pages::charts_theming::ChartsThemingPage {} },
                "charts-api-chart" => rsx! { pages::charts_api_chart::ChartsApiChartPage {} },
                "charts-api-world-map" => rsx! { pages::charts_api_world_map::ChartsApiWorldMapPage {} },
                "charts-api-sync" => rsx! { pages::charts_api_sync::ChartsApiSyncPage {} },
                "charts-accessibility" => rsx! { pages::charts_accessibility::ChartsAccessibilityPage {} },
                p if p.starts_with("ui-") => rsx! { pages::ui::UiRouterPage { page: p, on_navigate: move |id| active_page.set(id) } },
                "data-grid" => rsx! { pages::data_grid::DataGridPage {} },
                "data-grid-compound" => rsx! { pages::data_grid::DataGridCompoundPage {} },
                "data-grid-filters" => rsx! { pages::data_grid::DataGridFiltersPage {} },
                "data-grid-layout" => rsx! { pages::data_grid::DataGridLayoutPage {} },
                "data-grid-remote" => rsx! { pages::data_grid::DataGridRemotePage {} },
                "data-grid-virtual" => rsx! { pages::data_grid::DataGridVirtualPage {} },
                "data-grid-api" => rsx! { pages::data_grid::DataGridApiPage {} },
                "showcase" => rsx! { pages::showcase::ShowcasePage {} },
                "harness" => rsx! { pages::harness::HarnessPage {} },
                _ => rsx! { pages::overview::OverviewPage {} },
            }
        }
    }
}

fn quick_install_for(pkg: &str) -> &'static str {
    match pkg {
        "ui" => "cargo add adoreka-kit -F ui-full",
        "data-grid" => "cargo add adoreka-kit -F data-grid-full",
        "charts" => "cargo add adoreka-kit -F charts-full",
        _ => "cargo add adoreka-kit",
    }
}

#[component]
fn AdorekaLogo() -> Element {
    rsx! {
        svg {
            width: "22",
            height: "22",
            view_box: "0 0 32 32",
            fill: "none",
            "aria-hidden": "true",
            rect { width: "32", height: "32", rx: "8", fill: "#18181b" }
            path { d: "M16 6L26 24H21.2L16 14.4L10.8 24H6L16 6Z", fill: "#38bdf8" }
            circle { cx: "16", cy: "22.5", r: "2.5", fill: "#818cf8" }
        }
    }
}

#[component]
fn SiteFooter(on_navigate: EventHandler<&'static str>) -> Element {
    rsx! {
        DocsFooter {
            brand_name: "Adoreka Kit",
            tagline: "Pure-Rust, headless-first UI, Charts, 177-country 3D WorldMap, and Data Grid toolkit for Dioxus 0.8.",
            columns: FOOTER_COLUMNS,
            copyright: "Dual-licensed MIT / Apache-2.0 · Built with Dioxus 0.8 & dx-docs-kit",
            logo: Some(rsx! { AdorekaLogo {} }),
            on_select: Some(on_navigate),
        }
    }
}
