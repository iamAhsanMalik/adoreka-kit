//! CSS token reference, keyboard shortcuts, and guide snippets (unified `adoreka_kit` imports).

use super::{KeyRow, TokenRow};

/// Canonical CSS custom property tokens for charts and `WorldMap`.
pub const CSS_TOKENS: &[TokenRow] = &[
    TokenRow {
        token: "--dx-bg",
        dark: "#09090b",
        light: "#ffffff",
        usage: "Page background surface",
    },
    TokenRow {
        token: "--dx-surface",
        dark: "#101013",
        light: "#fafafa",
        usage: "Card and panel fill",
    },
    TokenRow {
        token: "--dx-fg",
        dark: "#fafafa",
        light: "#09090b",
        usage: "Primary text & SVG labels",
    },
    TokenRow {
        token: "--dx-muted",
        dark: "#8b8b96",
        light: "#52525b",
        usage: "Secondary copy & axis ticks",
    },
    TokenRow {
        token: "--dx-accent",
        dark: "#5e6ad2",
        light: "#4f46e5",
        usage: "Active tabs, focus rings, pins",
    },
    TokenRow {
        token: "--dx-chart-surface",
        dark: "#111114",
        light: "#ffffff",
        usage: "Stroke cutout around bars, dots, and callout badges",
    },
    TokenRow {
        token: "--dx-chart-grid",
        dark: "#e4e4e7",
        light: "#0f172a",
        usage: "Subtle chart reference gridlines",
    },
    TokenRow {
        token: "--dx-chart-grid-strong",
        dark: "#f4f4f5",
        light: "#0f172a",
        usage: "Zero-baseline and emphasized axis reference lines",
    },
    TokenRow {
        token: "--dx-chart-candle-up",
        dark: "#22c55e",
        light: "#16a34a",
        usage: "Bullish OHLC candlestick wick & body fill",
    },
    TokenRow {
        token: "--dx-chart-candle-down",
        dark: "#f43f5e",
        light: "#e11d48",
        usage: "Bearish OHLC candlestick wick & body fill",
    },
    TokenRow {
        token: "--dx-tooltip-bg",
        dark: "#09090b",
        light: "#ffffff",
        usage: "Floating and pinned tooltip card background",
    },
    TokenRow {
        token: "--dx-map-ocean",
        dark: "#0b1220",
        light: "#e0f2fe",
        usage: "WorldMap ocean & Globe sphere",
    },
    TokenRow {
        token: "--dx-map-land",
        dark: "#1e293b",
        light: "#cbd5e1",
        usage: "WorldMap continent polygons",
    },
    TokenRow {
        token: "--dx-map-land-stroke",
        dark: "#475569",
        light: "#64748b",
        usage: "WorldMap continent outline stroke",
    },
    TokenRow {
        token: "--dx-map-border",
        dark: "#52525b",
        light: "#94a3b8",
        usage: "WorldMap sphere/frame border and graticule parallels",
    },
];

/// Keyboard navigation shortcuts for charts and `WorldMap`.
pub const KEYBOARD_ROWS: &[KeyRow] = &[
    KeyRow {
        key: "ArrowRight / ArrowDown",
        scope: "chart::Canvas & world_map::Canvas",
        behavior: "Step forward to next data category or pinned country.",
    },
    KeyRow {
        key: "ArrowLeft / ArrowUp",
        scope: "chart::Canvas & world_map::Canvas",
        behavior: "Step backward to previous category or pinned country.",
    },
    KeyRow {
        key: "Home / End",
        scope: "chart::Canvas & world_map::Canvas",
        behavior: "Jump directly to first or last data category / pinned country.",
    },
    KeyRow {
        key: "Escape",
        scope: "Canvas & PreviewWindow",
        behavior: "Dismiss active tooltip or exit fullscreen preview.",
    },
    KeyRow {
        key: "Enter / Space",
        scope: "chart::Legend",
        behavior: "Toggle series visibility (last visible series is protected).",
    },
];

/// CSS layering and token customization example.
pub const CODE_THEMING: &str = r#"@layer adoreka.tokens, adoreka.components;

@layer adoreka.tokens {
  .adoreka-styled {
    --chart-surface: var(--kit-surface-1, #111114);
    --dx-chart-surface: var(--kit-surface-1, #111114);
    --dx-chart-candle-up: #22c55e;
    --dx-chart-candle-down: #f43f5e;
    --dx-map-ocean: #0b1220;
    --dx-map-land: #1e293b;
  }
}

[data-chart-legend-item][data-hidden="true"] {
  opacity: 0.45;
  text-decoration: line-through;
}"#;

/// Cross-chart `SyncGroup` usage example using unified `adoreka_kit` imports.
pub const CODE_SYNCGROUP: &str = r"use adoreka_kit::prelude::*;
use dioxus::prelude::*;

chart::SyncGroup {
    enabled: true,
    chart::Root {
        kind: ChartKind::StackedArea,
        series: gmv_series,
        chart::Legend {}
        chart::Canvas {}
        chart::Tooltip {}
    }
    chart::Root {
        kind: ChartKind::Line,
        series: velocity_series,
        chart::Legend {}
        chart::Canvas {}
        chart::Tooltip {}
    }
}";
