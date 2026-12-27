//! Multi-package navigation definitions, right-rail snapshot stats, and sponsor card.

mod icons;
mod ui;

use std::sync::OnceLock;

use dx_docs_kit::prelude::*;

pub use icons::nav_icons;

static TOP_NAV_CACHE: OnceLock<Vec<TopNavItem>> = OnceLock::new();

/// Right-rail GitHub Sponsors card displayed across docs pages.
pub const SPONSOR_PROMO: RailPromo = RailPromo {
    eyebrow: "OPEN SOURCE",
    title: "Sponsor Adoreka Kit",
    description: "Back pure-Rust Dioxus 0.8 Charts, UI, and Data Grid development and get your logo featured.",
    cta_label: "Become a Sponsor →",
    href: "https://github.com/sponsors/iamAhsanMalik",
};

/// Top-level package sections shown in the `dx-docs-kit` sidebar switcher.
pub const PACKAGES: &[PackageSection] = &[
    PackageSection {
        id: "overview",
        label: "Overview",
        description: Some("Quickstart, Cargo features, and engineering standards"),
        badge: None,
        icon: Some(NavIcon::FileText),
    },
    PackageSection {
        id: "charts",
        label: "Charts",
        description: Some("16+ pure-Rust chart kinds and 3D WorldMap"),
        badge: Some("v0.1"),
        icon: Some(NavIcon::AreaChart),
    },
    PackageSection {
        id: "ui",
        label: "UI",
        description: Some("105 headless & styled Dioxus 0.8 UI primitives"),
        badge: Some("105"),
        icon: Some(NavIcon::Layers),
    },
    PackageSection {
        id: "data-grid",
        label: "Grid",
        description: Some("Virtualized 100K-row pure-Rust data grid"),
        badge: Some("v0.1"),
        icon: Some(NavIcon::Table),
    },
    PackageSection {
        id: "showcase",
        label: "Showcase",
        description: Some("Real-world SaaS executive analytics deck"),
        badge: None,
        icon: Some(NavIcon::Sparkles),
    },
];

/// Top-bar navigation links shared between Landing and Docs modes.
pub fn top_nav() -> &'static [TopNavItem] {
    TOP_NAV_CACHE
        .get_or_init(|| {
            vec![
                TopNavItem { id: "landing", label: "Home", href: None, active_ids: &["landing"] },
                TopNavItem {
                    id: "getting-started",
                    label: "Docs",
                    href: None,
                    active_ids: &["getting-started", "feature-flags", "architecture"],
                },
                TopNavItem {
                    id: "charts-area",
                    label: "Charts",
                    href: None,
                    active_ids: &[
                        "charts-area",
                        "charts-line",
                        "charts-bar",
                        "charts-radial",
                        "charts-financial",
                        "charts-world-map",
                        "charts-studio",
                        "charts-enterprise-lab",
                        "charts-perf-lab",
                        "charts-theming",
                        "charts-api-chart",
                        "charts-api-world-map",
                        "charts-api-sync",
                        "charts-accessibility",
                    ],
                },
                TopNavItem {
                    id: "ui-overview",
                    label: "UI",
                    href: None,
                    active_ids: ui::ui_active_ids(),
                },
                TopNavItem {
                    id: "data-grid",
                    label: "Data Grid",
                    href: None,
                    active_ids: &[
                        "data-grid",
                        "data-grid-compound",
                        "data-grid-filters",
                        "data-grid-layout",
                        "data-grid-remote",
                        "data-grid-virtual",
                        "data-grid-api",
                    ],
                },
                TopNavItem {
                    id: "showcase",
                    label: "Showcase",
                    href: None,
                    active_ids: &["showcase"],
                },
            ]
        })
        .as_slice()
}

/// Right-rail library snapshot stats.
pub const SNAPSHOT_STATS: &[SnapshotStat] = &[
    SnapshotStat { label: "Dioxus", value: "0.8" },
    SnapshotStat { label: "Edition", value: "2024" },
    SnapshotStat { label: "Unsafe", value: "Forbid" },
    SnapshotStat { label: "License", value: "MIT / Apache-2.0" },
];

/// Sidebar groups for a given package id.
pub fn nav_groups_for(pkg: &str) -> &'static [&'static str] {
    match pkg {
        "charts" => {
            &["Cartesian", "Radial & Finance", "Geospatial", "Interactive Labs", "Guides & API"]
        }
        "ui" => ui::ui_nav_groups(),
        "data-grid" => &["Data Grid", "Guides & API"],
        "showcase" => &["Reference Apps"],
        _ => &["Getting Started", "Ecosystem"],
    }
}

const DATA_GRID_NAV: &[NavEntry] = &[
    NavEntry {
        id: "data-grid",
        label: "Interactive Grid",
        group: "Data Grid",
        badge: Some("Live"),
    },
    NavEntry {
        id: "data-grid-compound",
        label: "Compound Parts",
        group: "Data Grid",
        badge: Some("19"),
    },
    NavEntry {
        id: "data-grid-filters",
        label: "Filters & Multi-Sort",
        group: "Data Grid",
        badge: Some("AND/OR"),
    },
    NavEntry {
        id: "data-grid-layout",
        label: "Pinning & Grouping",
        group: "Data Grid",
        badge: Some("Persist"),
    },
    NavEntry {
        id: "data-grid-remote",
        label: "Remote Query & Spinner",
        group: "Data Grid",
        badge: Some("Async"),
    },
    NavEntry {
        id: "data-grid-virtual",
        label: "Virtualization & Hook",
        group: "Data Grid",
        badge: Some("10K"),
    },
    NavEntry {
        id: "data-grid-api",
        label: "API & ARIA Reference",
        group: "Guides & API",
        badge: Some("19"),
    },
];

/// Sidebar navigation entries for a given package id.
pub fn nav_items_for(pkg: &str) -> &'static [NavEntry] {
    match pkg {
        "charts" => &[
            NavEntry {
                id: "charts-area",
                label: "Area & Stacked",
                group: "Cartesian",
                badge: Some("3"),
            },
            NavEntry {
                id: "charts-line",
                label: "Line, Scatter & Sparkline",
                group: "Cartesian",
                badge: Some("3"),
            },
            NavEntry {
                id: "charts-bar",
                label: "Bar, Diverging & Waterfall",
                group: "Cartesian",
                badge: Some("5"),
            },
            NavEntry {
                id: "charts-radial",
                label: "Donut, Pie, Radial & Radar",
                group: "Radial & Finance",
                badge: Some("4"),
            },
            NavEntry {
                id: "charts-financial",
                label: "Candlestick & OHLC",
                group: "Radial & Finance",
                badge: Some("OHLC"),
            },
            NavEntry {
                id: "charts-world-map",
                label: "3D WorldMap",
                group: "Geospatial",
                badge: Some("5"),
            },
            NavEntry {
                id: "charts-studio",
                label: "Data Studio",
                group: "Interactive Labs",
                badge: Some("CSV"),
            },
            NavEntry {
                id: "charts-enterprise-lab",
                label: "Scales & Export Lab",
                group: "Interactive Labs",
                badge: Some("Lab"),
            },
            NavEntry {
                id: "charts-perf-lab",
                label: "Performance Lab",
                group: "Interactive Labs",
                badge: Some("LTTB"),
            },
            NavEntry {
                id: "charts-theming",
                label: "Theming & CSS Tokens",
                group: "Guides & API",
                badge: None,
            },
            NavEntry {
                id: "charts-api-chart",
                label: "chart::* Reference",
                group: "Guides & API",
                badge: Some("16"),
            },
            NavEntry {
                id: "charts-api-world-map",
                label: "world_map::* Reference",
                group: "Guides & API",
                badge: None,
            },
            NavEntry {
                id: "charts-api-sync",
                label: "SyncGroup & Hooks",
                group: "Guides & API",
                badge: None,
            },
            NavEntry {
                id: "charts-accessibility",
                label: "Accessibility & ARIA",
                group: "Guides & API",
                badge: Some("AA"),
            },
        ],
        "ui" => ui::ui_nav_items(),
        "data-grid" => DATA_GRID_NAV,
        "showcase" => &[NavEntry {
            id: "showcase",
            label: "SaaS Analytics Deck",
            group: "Reference Apps",
            badge: Some("Live"),
        }],
        _ => &[
            NavEntry {
                id: "getting-started",
                label: "Introduction",
                group: "Getting Started",
                badge: None,
            },
            NavEntry {
                id: "feature-flags",
                label: "Feature Flags",
                group: "Getting Started",
                badge: None,
            },
            NavEntry {
                id: "architecture",
                label: "Standards & Roadmap",
                group: "Ecosystem",
                badge: None,
            },
        ],
    }
}

/// Default landing page id when switching to a package tab.
pub fn default_page_for_package(pkg: &str) -> &'static str {
    match pkg {
        "charts" => "charts-area",
        "ui" => "ui-overview",
        "data-grid" => "data-grid",
        "showcase" => "showcase",
        _ => "getting-started",
    }
}

/// Maps any page id back to its owning package tab.
pub fn package_for_page(page: &str) -> &'static str {
    if page.starts_with("charts-") {
        "charts"
    } else if page.starts_with("ui-") {
        "ui"
    } else if page.starts_with("data-grid") {
        "data-grid"
    } else if page == "showcase" {
        "showcase"
    } else {
        "overview"
    }
}
