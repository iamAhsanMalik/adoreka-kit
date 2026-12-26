//! Hash-based deep-linking (`#/charts`, `#/ui`, `#/data-grid`, `#/docs`) and per-page SEO metadata.

/// Resolves a URL hash (trimmed of `#` and leading `/`) to an internal page id.
pub fn route_from_hash(hash: Option<&str>) -> &'static str {
    let normalized = hash
        .unwrap_or_default()
        .trim()
        .trim_start_matches('#')
        .trim_start_matches('/')
        .trim_end_matches('/');

    match normalized {
        "" | "landing" | "home" => "landing",
        "docs/features" | "feature-flags" | "features" => "feature-flags",
        "docs/architecture" | "architecture" | "standards" => "architecture",
        "charts" | "charts/area" | "charts-area" => "charts-area",
        "charts/line" | "charts-line" => "charts-line",
        "charts/bar" | "charts-bar" => "charts-bar",
        "charts/radial" | "charts-radial" => "charts-radial",
        "charts/financial" | "charts-financial" => "charts-financial",
        "charts/world-map" | "charts-world-map" | "world-map" => "charts-world-map",
        "ui" | "ui-overview" => "ui-overview",
        "data-grid" | "grid" => "data-grid",
        "showcase" => "showcase",
        // Covers "docs", "getting-started", "overview", and unknown routes.
        _ => "getting-started",
    }
}

/// Converts an internal page id into its canonical shareable URL hash route.
pub fn hash_for_page(page: &str) -> &'static str {
    match page {
        "landing" => "landing",
        "feature-flags" => "/docs/features",
        "architecture" => "/docs/architecture",
        "charts-area" => "/charts",
        "charts-line" => "/charts/line",
        "charts-bar" => "/charts/bar",
        "charts-radial" => "/charts/radial",
        "charts-financial" => "/charts/financial",
        "charts-world-map" => "/charts/world-map",
        "ui-overview" => "/ui",
        "data-grid" => "/data-grid",
        "showcase" => "/showcase",
        // Covers "getting-started" and any fallback docs route.
        _ => "/docs",
    }
}

/// Returns dynamic `(page_title, meta_description)` for SEO and browser tab clarity.
pub fn seo_for_page(page: &str) -> (&'static str, &'static str) {
    match page {
        "charts-area" => (
            "Area & Stacked Charts — Adoreka Kit for Dioxus 0.8",
            "Pure-Rust SVG and Canvas2D Area & Stacked Area charts with interactive tooltips and opt-in styling.",
        ),
        "charts-line" => (
            "Line & Sparkline Charts — Adoreka Kit for Dioxus 0.8",
            "High-precision pure-Rust Line charts with SLA reference lines and compact KPI Sparklines.",
        ),
        "charts-bar" => (
            "Bar & Stacked Bar Charts — Adoreka Kit for Dioxus 0.8",
            "Grouped, stacked, horizontal, diverging, and waterfall bar charts for Dioxus 0.8.",
        ),
        "charts-radial" => (
            "Donut & Radar Charts — Adoreka Kit for Dioxus 0.8",
            "Pure-Rust SVG Pie, Donut, and multi-axis Radar polar charts for Dioxus 0.8.",
        ),
        "charts-financial" => (
            "Candlestick & OHLC Charts — Adoreka Kit for Dioxus 0.8",
            "Financial Candlestick and OHLC Bar charts with volume panes, SMA, EMA, and Bollinger Bands.",
        ),
        "charts-world-map" => (
            "177-Country 3D WorldMap — Adoreka Kit for Dioxus 0.8",
            "Pure-Rust Natural Earth 1:110m 3D Orthographic Globe and 2D Flat WorldMap for Dioxus 0.8.",
        ),
        "ui-overview" => (
            "Headless & Styled UI Pillar — Adoreka Kit for Dioxus 0.8",
            "Headless-first Dioxus 0.8 UI primitives with opt-in layered Adoreka design tokens.",
        ),
        "data-grid" => (
            "Virtualized Data Grid Pillar — Adoreka Kit for Dioxus 0.8",
            "Pure-Rust virtualized 100K-row Data Grid engine for Dioxus 0.8.",
        ),
        "showcase" => (
            "Executive SaaS Analytics Showcase — Adoreka Kit",
            "Live pure-Rust SaaS executive analytics deck built with adoreka-kit and dx-docs-kit.",
        ),
        "feature-flags" => (
            "Cargo Feature Flags — Adoreka Kit",
            "Fine-grained headless-first Cargo feature flags for lean compile times and small WASM bundles.",
        ),
        "architecture" => (
            "Engineering Standards & Roadmap — Adoreka Kit",
            "Zero unsafe, zero document::eval, strict Clippy, cargo-deny, and vertical-slice architecture.",
        ),
        "getting-started" => (
            "Getting Started — Adoreka Kit for Dioxus 0.8",
            "Install adoreka-kit and compose pure-Rust Charts, 3D WorldMap, UI, and Data Grid in Dioxus 0.8.",
        ),
        _ => (
            "Adoreka Kit — Pure-Rust UI, Charts, 3D WorldMap & Data Grid for Dioxus 0.8",
            "All-in-one, headless-first, feature-gated UI, Charts, 177-country 3D WorldMap, and Data Grid toolkit for Dioxus 0.8.",
        ),
    }
}
