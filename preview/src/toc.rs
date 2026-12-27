//! Per-page `ON THIS PAGE` table of contents anchors for `preview/`.

use dx_docs_kit::prelude::*;

const TOC_OVERVIEW: &[TocEntry] = &[
    TocEntry { id: "intro", label: "Introduction" },
    TocEntry { id: "quickstart", label: "Quickstart" },
];
const TOC_FEATURES: &[TocEntry] = &[TocEntry { id: "features", label: "Cargo Feature Flags" }];
const TOC_ARCH: &[TocEntry] = &[
    TocEntry { id: "standards", label: "Engineering Standards" },
    TocEntry { id: "roadmap", label: "Ecosystem Roadmap" },
];
const TOC_AREA: &[TocEntry] = &[
    TocEntry { id: "area-overview", label: "Area & Stacked" },
    TocEntry { id: "area-live", label: "Interactive Stage" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props-ref", label: "Props Reference" },
    TocEntry { id: "data-attributes", label: "Data Attributes" },
    TocEntry { id: "css-variables", label: "CSS Variables" },
];
const TOC_LINE: &[TocEntry] = &[
    TocEntry { id: "line-overview", label: "Line, Scatter & Sparkline" },
    TocEntry { id: "line-live", label: "Interactive Stage" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props-ref", label: "Props Reference" },
    TocEntry { id: "data-attributes", label: "Data Attributes" },
    TocEntry { id: "css-variables", label: "CSS Variables" },
];
const TOC_BAR: &[TocEntry] = &[
    TocEntry { id: "bar-overview", label: "Bar, Diverging & Waterfall" },
    TocEntry { id: "bar-live", label: "Interactive Stage" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props-ref", label: "Props Reference" },
    TocEntry { id: "data-attributes", label: "Data Attributes" },
    TocEntry { id: "css-variables", label: "CSS Variables" },
];
const TOC_RADIAL: &[TocEntry] = &[
    TocEntry { id: "radial-overview", label: "Donut, Pie, Radial & Radar" },
    TocEntry { id: "radial-live", label: "Interactive Stage" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props-ref", label: "Props Reference" },
    TocEntry { id: "data-attributes", label: "Data Attributes" },
    TocEntry { id: "css-variables", label: "CSS Variables" },
];
const TOC_FINANCIAL: &[TocEntry] = &[
    TocEntry { id: "financial-overview", label: "Candlestick & OHLC" },
    TocEntry { id: "financial-live", label: "Interactive Stage" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props-ref", label: "Props Reference" },
    TocEntry { id: "data-attributes", label: "Data Attributes" },
    TocEntry { id: "css-variables", label: "CSS Variables" },
];
const TOC_WORLD_MAP: &[TocEntry] = &[
    TocEntry { id: "world-map-overview", label: "3D Globe & 2D Flat Map" },
    TocEntry { id: "world-map-live", label: "Interactive Stage" },
    TocEntry { id: "worldmap-parts", label: "Anatomy & Parts" },
    TocEntry { id: "worldmap-props", label: "Props Reference" },
    TocEntry { id: "worldmap-attrs", label: "Data Attributes" },
    TocEntry { id: "worldmap-methods", label: "Context Methods" },
];
const TOC_STUDIO: &[TocEntry] = &[
    TocEntry { id: "studio-overview", label: "Data Studio" },
    TocEntry { id: "studio-presets", label: "Presets & Input" },
    TocEntry { id: "studio-live", label: "Live Preview" },
    TocEntry { id: "studio-codegen", label: "Generated Code" },
];
const TOC_ENTERPRISE_LAB: &[TocEntry] = &[
    TocEntry { id: "lab-overview", label: "Overview" },
    TocEntry { id: "lab-live", label: "Experiments" },
    TocEntry { id: "lab-export", label: "SVG & CSV Output" },
];
const TOC_PERF_LAB: &[TocEntry] = &[
    TocEntry { id: "perf-overview", label: "Overview" },
    TocEntry { id: "perf-live", label: "Benchmark Stage" },
    TocEntry { id: "perf-history", label: "Recorded Snapshots" },
];
const TOC_THEMING: &[TocEntry] = &[
    TocEntry { id: "headless-model", label: "Headless Styling Model" },
    TocEntry { id: "css-tokens", label: "CSS Custom Properties" },
    TocEntry { id: "data-attrs", label: "Data Attributes" },
];
const TOC_API_CHART: &[TocEntry] = &[
    TocEntry { id: "chart-kinds", label: "All 16 ChartKinds" },
    TocEntry { id: "chart-parts", label: "Anatomy & Parts" },
    TocEntry { id: "chart-root-props", label: "chart::Root Props" },
    TocEntry { id: "chart-data-attrs", label: "Data Attributes" },
];
const TOC_API_WM: &[TocEntry] = &[
    TocEntry { id: "wm-parts", label: "Anatomy & Parts" },
    TocEntry { id: "wm-root-props", label: "world_map::Root Props" },
    TocEntry { id: "wm-attrs", label: "Data Attributes" },
    TocEntry { id: "wm-context", label: "use_world_map() Methods" },
];
const TOC_API_SYNC: &[TocEntry] = &[
    TocEntry { id: "sync-overview", label: "Cross-Chart SyncGroup" },
    TocEntry { id: "sync-live", label: "Live SyncGroup" },
    TocEntry { id: "sync-code", label: "Usage Example" },
    TocEntry { id: "hooks-table", label: "Context Hooks" },
];
const TOC_A11Y: &[TocEntry] = &[
    TocEntry { id: "wcag-summary", label: "WCAG 2.2 AA Compliance" },
    TocEntry { id: "keyboard-nav", label: "Keyboard Shortcuts" },
    TocEntry { id: "aria-roles", label: "ARIA & Screen Reader Roles" },
];
const TOC_UI_OVERVIEW: &[TocEntry] = &[
    TocEntry { id: "ui-overview", label: "Overview" },
    TocEntry { id: "ui-core-live", label: "Interactive Stage" },
    TocEntry { id: "ui-core-notes", label: "Headless Contract" },
];
const TOC_UI_FORMS: &[TocEntry] = &[
    TocEntry { id: "ui-forms-overview", label: "Forms & Filters" },
    TocEntry { id: "ui-forms-live", label: "Interactive Stage" },
];
const TOC_UI_ENTERPRISE: &[TocEntry] = &[
    TocEntry { id: "ui-enterprise-overview", label: "Enterprise & Shell" },
    TocEntry { id: "ui-enterprise-live", label: "Interactive Stage" },
];
const TOC_UI_API: &[TocEntry] = &[
    TocEntry { id: "ui-api-overview", label: "Overview" },
    TocEntry { id: "ui-families", label: "106 Primitive Families" },
    TocEntry { id: "ui-tokens", label: "CSS Tokens" },
    TocEntry { id: "ui-keys", label: "Keyboard & ARIA" },
];
const TOC_UI_COMPONENT: &[TocEntry] = &[
    TocEntry { id: "overview", label: "Overview" },
    TocEntry { id: "playground", label: "Interactive Playground" },
    TocEntry { id: "anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "props", label: "Props & Variants" },
    TocEntry { id: "styling", label: "Styling & Data Attrs" },
    TocEntry { id: "accessibility", label: "Accessibility & Keys" },
];
const TOC_GRID: &[TocEntry] = &[
    TocEntry { id: "grid-overview", label: "Data Grid" },
    TocEntry { id: "grid-live", label: "Interactive Stage" },
    TocEntry { id: "grid-highlights", label: "Highlights" },
];
const TOC_GRID_COMPOUND: &[TocEntry] = &[
    TocEntry { id: "grid-compound-overview", label: "Overview" },
    TocEntry { id: "grid-compound-live", label: "Compound Stage" },
];
const TOC_GRID_FILTERS: &[TocEntry] = &[
    TocEntry { id: "grid-filters-overview", label: "Overview" },
    TocEntry { id: "grid-filters-live", label: "Filters & Multi-Sort" },
];
const TOC_GRID_LAYOUT: &[TocEntry] = &[
    TocEntry { id: "grid-layout-overview", label: "Overview" },
    TocEntry { id: "grid-layout-live", label: "Layout & Grouping" },
];
const TOC_GRID_REMOTE: &[TocEntry] = &[
    TocEntry { id: "grid-remote-overview", label: "Overview" },
    TocEntry { id: "grid-remote-live", label: "Remote Query Stage" },
];
const TOC_GRID_VIRTUAL: &[TocEntry] = &[
    TocEntry { id: "grid-scale-overview", label: "Scale & Hooks" },
    TocEntry { id: "grid-virtual", label: "10K Virtualization" },
    TocEntry { id: "grid-hook", label: "use_data_grid Cards" },
];
const TOC_GRID_API: &[TocEntry] = &[
    TocEntry { id: "grid-api-overview", label: "Reference" },
    TocEntry { id: "grid-anatomy", label: "Anatomy & Parts" },
    TocEntry { id: "grid-props", label: "Props Reference" },
    TocEntry { id: "grid-attrs", label: "Data Attributes" },
    TocEntry { id: "grid-tokens", label: "CSS Variables" },
    TocEntry { id: "grid-keys", label: "Keyboard Shortcuts" },
];
const TOC_SHOWCASE: &[TocEntry] = &[
    TocEntry { id: "showcase-overview", label: "SaaS Analytics Deck" },
    TocEntry { id: "showcase-live", label: "Live Multi-Widget View" },
];

/// Per-page `ON THIS PAGE` table of contents entries.
pub fn toc_for(page: &str) -> &'static [TocEntry] {
    match page {
        "feature-flags" => TOC_FEATURES,
        "architecture" => TOC_ARCH,
        "charts-area" => TOC_AREA,
        "charts-line" => TOC_LINE,
        "charts-bar" => TOC_BAR,
        "charts-radial" => TOC_RADIAL,
        "charts-financial" => TOC_FINANCIAL,
        "charts-world-map" => TOC_WORLD_MAP,
        "charts-studio" => TOC_STUDIO,
        "charts-enterprise-lab" => TOC_ENTERPRISE_LAB,
        "charts-perf-lab" => TOC_PERF_LAB,
        "charts-theming" => TOC_THEMING,
        "charts-api-chart" => TOC_API_CHART,
        "charts-api-world-map" => TOC_API_WM,
        "charts-api-sync" => TOC_API_SYNC,
        "charts-accessibility" => TOC_A11Y,
        "ui-overview" => TOC_UI_OVERVIEW,
        "ui-forms" => TOC_UI_FORMS,
        "ui-enterprise" => TOC_UI_ENTERPRISE,
        "ui-api" => TOC_UI_API,
        "data-grid" => TOC_GRID,
        "data-grid-compound" => TOC_GRID_COMPOUND,
        "data-grid-filters" => TOC_GRID_FILTERS,
        "data-grid-layout" => TOC_GRID_LAYOUT,
        "data-grid-remote" => TOC_GRID_REMOTE,
        "data-grid-virtual" => TOC_GRID_VIRTUAL,
        "data-grid-api" => TOC_GRID_API,
        "showcase" => TOC_SHOWCASE,
        _ if crate::pages::ui::registry::find_by_id(page).is_some() => TOC_UI_COMPONENT,
        _ => TOC_OVERVIEW,
    }
}
