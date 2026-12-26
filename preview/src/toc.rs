//! Per-page `ON THIS PAGE` table of contents anchors for `preview/`.

use dx_docs_kit::prelude::*;

const TOC_OVERVIEW: &[TocEntry] = &[
    TocEntry {
        id: "intro",
        label: "Introduction",
    },
    TocEntry {
        id: "quickstart",
        label: "Quickstart",
    },
];
const TOC_FEATURES: &[TocEntry] = &[TocEntry {
    id: "features",
    label: "Cargo Feature Flags",
}];
const TOC_ARCH: &[TocEntry] = &[
    TocEntry {
        id: "standards",
        label: "Engineering Standards",
    },
    TocEntry {
        id: "roadmap",
        label: "Ecosystem Roadmap",
    },
];
const TOC_AREA: &[TocEntry] = &[
    TocEntry {
        id: "area-overview",
        label: "Area & Stacked Area",
    },
    TocEntry {
        id: "area-live",
        label: "Interactive Stage",
    },
];
const TOC_LINE: &[TocEntry] = &[
    TocEntry {
        id: "line-overview",
        label: "Line & Sparkline",
    },
    TocEntry {
        id: "line-live",
        label: "Interactive Stage",
    },
];
const TOC_BAR: &[TocEntry] = &[
    TocEntry {
        id: "bar-overview",
        label: "Bar & Stacked Bar",
    },
    TocEntry {
        id: "bar-live",
        label: "Interactive Stage",
    },
];
const TOC_RADIAL: &[TocEntry] = &[
    TocEntry {
        id: "radial-overview",
        label: "Donut & Radar",
    },
    TocEntry {
        id: "radial-live",
        label: "Interactive Stage",
    },
];
const TOC_FINANCIAL: &[TocEntry] = &[
    TocEntry {
        id: "financial-overview",
        label: "Candlestick & Indicators",
    },
    TocEntry {
        id: "financial-live",
        label: "Interactive Stage",
    },
];
const TOC_WORLD_MAP: &[TocEntry] = &[
    TocEntry {
        id: "world-map-overview",
        label: "3D Globe & 2D Flat Map",
    },
    TocEntry {
        id: "world-map-live",
        label: "Interactive Stage",
    },
];
const TOC_UI: &[TocEntry] = &[TocEntry {
    id: "ui-pillar",
    label: "UI Pillar & Sync",
}];
const TOC_GRID: &[TocEntry] = &[TocEntry {
    id: "grid-pillar",
    label: "Data Grid Roadmap",
}];
const TOC_SHOWCASE: &[TocEntry] = &[
    TocEntry {
        id: "showcase-overview",
        label: "SaaS Analytics Deck",
    },
    TocEntry {
        id: "showcase-live",
        label: "Live Multi-Widget View",
    },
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
        "ui-overview" => TOC_UI,
        "data-grid" => TOC_GRID,
        "showcase" => TOC_SHOWCASE,
        _ => TOC_OVERVIEW,
    }
}
