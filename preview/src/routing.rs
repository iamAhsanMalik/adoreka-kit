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
        "charts/studio" | "charts-studio" | "studio" => "charts-studio",
        "charts/scales-export" | "charts-enterprise-lab" | "scales-export" => {
            "charts-enterprise-lab"
        }
        "charts/perf-lab" | "charts-perf-lab" | "perf-lab" => "charts-perf-lab",
        "charts/theming" | "charts-theming" | "theming" => "charts-theming",
        "charts/api" | "charts-api-chart" | "api-chart" => "charts-api-chart",
        "charts/api/world-map" | "charts-api-world-map" | "api-world-map" => "charts-api-world-map",
        "charts/api/sync" | "charts-api-sync" | "api-sync" => "charts-api-sync",
        "charts/accessibility" | "charts-accessibility" | "accessibility" => "charts-accessibility",
        "ui" | "ui-overview" => "ui-overview",
        "ui/forms" | "ui-forms" => "ui-forms",
        "ui/enterprise" | "ui-enterprise" => "ui-enterprise",
        "ui/api" | "ui-api" => "ui-api",
        "data-grid" | "grid" => "data-grid",
        "data-grid/compound" | "data-grid-compound" | "grid/compound" => "data-grid-compound",
        "data-grid/filters" | "data-grid-filters" | "grid/filters" => "data-grid-filters",
        "data-grid/layout" | "data-grid-layout" | "grid/layout" => "data-grid-layout",
        "data-grid/remote" | "data-grid-remote" | "grid/remote" => "data-grid-remote",
        "data-grid/virtual" | "data-grid-virtual" | "grid/virtual" => "data-grid-virtual",
        "data-grid/api" | "data-grid-api" | "grid/api" => "data-grid-api",
        "showcase" => "showcase",
        "harness" => "harness",
        // Covers "docs", "getting-started", "overview", and unknown routes.
        _ => crate::pages::ui::registry::find_by_hash(normalized)
            .map_or("getting-started", |entry| entry.id),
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
        "charts-studio" => "/charts/studio",
        "charts-enterprise-lab" => "/charts/scales-export",
        "charts-perf-lab" => "/charts/perf-lab",
        "charts-theming" => "/charts/theming",
        "charts-api-chart" => "/charts/api",
        "charts-api-world-map" => "/charts/api/world-map",
        "charts-api-sync" => "/charts/api/sync",
        "charts-accessibility" => "/charts/accessibility",
        "ui-overview" => "/ui",
        "ui-forms" => "/ui/forms",
        "ui-enterprise" => "/ui/enterprise",
        "ui-api" => "/ui/api",
        "data-grid" => "/data-grid",
        "data-grid-compound" => "/data-grid/compound",
        "data-grid-filters" => "/data-grid/filters",
        "data-grid-layout" => "/data-grid/layout",
        "data-grid-remote" => "/data-grid/remote",
        "data-grid-virtual" => "/data-grid/virtual",
        "data-grid-api" => "/data-grid/api",
        "showcase" => "/showcase",
        "harness" => "/harness",
        // Covers "getting-started" and any fallback docs route.
        _ => crate::pages::ui::registry::find_by_id(page).map_or("/docs", |entry| entry.hash),
    }
}

/// Returns dynamic `(page_title, meta_description)` for SEO and browser tab clarity.
pub fn seo_for_page(page: &str) -> (&'static str, &'static str) {
    if page.starts_with("charts-") {
        return charts_seo(page);
    }
    if page.starts_with("data-grid") {
        return grid_seo(page);
    }
    if page.starts_with("ui-") {
        return ui_seo(page);
    }
    match page {
        "showcase" => (
            "Executive SaaS Analytics Showcase — Adoreka Kit",
            "Live pure-Rust SaaS executive analytics deck built with adoreka-kit and dx-docs-kit.",
        ),
        "harness" => (
            "E2E Parity Harness — Adoreka Kit",
            "Playwright and WCAG 2.2 AA accessibility harness mounting all upstream benchmark primitives.",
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

fn charts_seo(page: &str) -> (&'static str, &'static str) {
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
        "charts-studio" => (
            "Charts Data Studio — Adoreka Kit for Dioxus 0.8",
            "Client-side CSV, TSV, and JSON studio with auto-schema inference and live Dioxus 0.8 code generation.",
        ),
        "charts-enterprise-lab" => (
            "Scales, Dual Axis & Export Lab — Adoreka Kit for Dioxus 0.8",
            "Interactive Log10, Time, Fixed Domain, Dual Y-axis, Brush Zoom, and SVG/CSV export verification lab.",
        ),
        "charts-perf-lab" => (
            "Charts Performance Lab — Adoreka Kit for Dioxus 0.8",
            "Interactive benchmark for columnar NumericSeries, adaptive LTTB downsampling, and SVG/Canvas2D switching.",
        ),
        "charts-theming" => (
            "Theming & CSS Tokens — Adoreka Kit for Dioxus 0.8",
            "Layered `@layer adoreka.tokens, adoreka.components` styling, custom properties, and data attributes.",
        ),
        "charts-api-chart" => (
            "chart::* API Reference — Adoreka Kit for Dioxus 0.8",
            "Complete API reference for all 16 ChartKinds, compound parts, props, and data attributes.",
        ),
        "charts-api-world-map" => (
            "world_map::* API Reference — Adoreka Kit for Dioxus 0.8",
            "Complete API reference for world_map::Root, Canvas, CountryCard, Legend, Tooltip, and camera hooks.",
        ),
        "charts-api-sync" => (
            "SyncGroup & Hooks — Adoreka Kit for Dioxus 0.8",
            "Synchronize hover and keyboard focus across sibling charts using chart::SyncGroup and typed hooks.",
        ),
        _ => (
            "Accessibility & ARIA — Adoreka Kit for Dioxus 0.8",
            "WCAG 2.2 AA compliance, keyboard navigation shortcuts, screen-reader tables, and live regions.",
        ),
    }
}

fn ui_seo(page: &str) -> (&'static str, &'static str) {
    if let Some(entry) = crate::pages::ui::registry::find_by_id(page) {
        return (entry.spec.title, entry.spec.description);
    }
    match page {
        "ui-forms" => (
            "Forms, Pickers & Filters — Adoreka Kit for Dioxus 0.8",
            "Accessible form wrappers, strength meters, roving choice cards, tag inputs, and filter toolbars for Dioxus 0.8.",
        ),
        "ui-enterprise" => (
            "Enterprise & App Shell — Adoreka Kit for Dioxus 0.8",
            "Stat cards, timelines, pricing cards, code blocks, menus, confirm dialogs, and command palettes for Dioxus 0.8.",
        ),
        "ui-api" => (
            "106-Primitive UI API & A11y — Adoreka Kit for Dioxus 0.8",
            "Complete family index for all 106 adoreka-headless primitives, CSS tokens, and WAI-ARIA guarantees.",
        ),
        _ => (
            "Core UI Controls — Adoreka Kit for Dioxus 0.8",
            "Headless-first Dioxus 0.8 UI primitives with opt-in layered @layer adoreka.* design tokens.",
        ),
    }
}

fn grid_seo(page: &str) -> (&'static str, &'static str) {
    match page {
        "data-grid-compound" => (
            "Compound Data Grid Parts — Adoreka Kit for Dioxus 0.8",
            "Compose all 19 compound RSX Data Grid parts with full ownership of markup and styling.",
        ),
        "data-grid-filters" => (
            "Data Grid Filters & Multi-Sort — Adoreka Kit for Dioxus 0.8",
            "Per-column FilterOp predicates, removable FilterChips, Combine::All/Any, and Shift+Click multi-sort.",
        ),
        "data-grid-layout" => (
            "Data Grid Pinning & Grouping — Adoreka Kit for Dioxus 0.8",
            "Column visibility, sticky pinning, custom widths, localStorage persist_key, and collapsible GroupHeader rows.",
        ),
        "data-grid-remote" => (
            "Remote Data Grid Query — Adoreka Kit for Dioxus 0.8",
            "Server-side pagination using on_query, remote_page, Spinner overlay, and live GridQuery inspection.",
        ),
        "data-grid-virtual" => (
            "10K Virtualization & use_data_grid — Adoreka Kit for Dioxus 0.8",
            "Fixed-height viewport virtualization and custom card galleries powered by use_data_grid for Dioxus 0.8.",
        ),
        "data-grid-api" => (
            "Data Grid API & ARIA Reference — Adoreka Kit for Dioxus 0.8",
            "Complete API reference for all 19 compound RSX parts, props, CSS tokens, and WAI-ARIA shortcuts.",
        ),
        _ => (
            "Interactive Data Grid — Adoreka Kit for Dioxus 0.8",
            "Headless-first virtualized Data Grid with sorting, filtering, inline editing, totals, and CSV export for Dioxus 0.8.",
        ),
    }
}

#[cfg(test)]
#[path = "ssr_smoke.rs"]
mod ssr_smoke;
