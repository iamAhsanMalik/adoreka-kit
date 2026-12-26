//! Unified `adoreka_kit::prelude::*` code snippets for all 16 `ChartKind`s and 5 `WorldMap` demos.

use adoreka_kit::prelude::ChartKind;

/// Returns `(styled_code, headless_code)` matching `kind` for `PreviewWindow`.
pub fn chart_snippets(kind: ChartKind) -> (&'static str, &'static str) {
    match kind {
        ChartKind::Area => (CODE_AREA_STYLED, CODE_AREA_HEADLESS),
        ChartKind::StackedArea => (CODE_STACKED_AREA_STYLED, CODE_STACKED_AREA_HEADLESS),
        ChartKind::StackedAreaExpanded => (CODE_EXPANDED_AREA_STYLED, CODE_EXPANDED_AREA_HEADLESS),
        ChartKind::Line => (CODE_LINE_STYLED, CODE_LINE_HEADLESS),
        ChartKind::Scatter => (CODE_SCATTER_STYLED, CODE_SCATTER_HEADLESS),
        ChartKind::Sparkline => (CODE_SPARKLINE_STYLED, CODE_SPARKLINE_HEADLESS),
        ChartKind::Bar => (CODE_BAR_STYLED, CODE_BAR_HEADLESS),
        ChartKind::StackedBar => (CODE_STACKED_BAR_STYLED, CODE_STACKED_BAR_HEADLESS),
        ChartKind::HorizontalBar => (CODE_HBAR_STYLED, CODE_HBAR_HEADLESS),
        ChartKind::DivergingBar => (CODE_DIVERGING_STYLED, CODE_DIVERGING_HEADLESS),
        ChartKind::Waterfall => (CODE_WATERFALL_STYLED, CODE_WATERFALL_HEADLESS),
        ChartKind::Donut => (CODE_DONUT_STYLED, CODE_DONUT_HEADLESS),
        ChartKind::Pie => (CODE_PIE_STYLED, CODE_PIE_HEADLESS),
        ChartKind::RadialBar => (CODE_RADIAL_STYLED, CODE_RADIAL_HEADLESS),
        ChartKind::Radar => (CODE_RADAR_STYLED, CODE_RADAR_HEADLESS),
        ChartKind::Candlestick | _ => (CODE_CANDLE_STYLED, CODE_CANDLE_HEADLESS),
    }
}

/// Returns `(styled_code, headless_code)` for the active `WorldMap` scenario.
pub fn world_map_snippets(scenario: &str) -> (&'static str, &'static str) {
    match scenario {
        "choropleth" => (WM_CHORO_STYLED, WM_CHORO_HEADLESS),
        "markers" => (WM_MARKERS_STYLED, WM_MARKERS_HEADLESS),
        "routes" => (WM_ROUTES_STYLED, WM_ROUTES_HEADLESS),
        "regions" => (WM_REGIONS_STYLED, WM_REGIONS_HEADLESS),
        _ => (WM_SEARCH_STYLED, WM_SEARCH_HEADLESS),
    }
}

const CODE_AREA_STYLED: &str = r#"use adoreka_kit::prelude::*;
use dioxus::prelude::*;

div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Area,
        curve: CurveKind::Monotone,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        chart::Header { chart::Title { "Cash Flow Inflow vs. Spend" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_AREA_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Area, curve: CurveKind::Monotone, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_STACKED_AREA_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::StackedArea,
        renderer: RendererMode::Auto,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
        chart::Header { chart::Title { "Cumulative ARR by Segment" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_STACKED_AREA_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::StackedArea, renderer: RendererMode::Auto, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_EXPANDED_AREA_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::StackedAreaExpanded,
        series,
        y_formatter: Some(ValueFormatter::new(|v| format!("{v:.0}%"))),
        chart::Header { chart::Title { "100% Normalized Channel Mix" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_EXPANDED_AREA_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::StackedAreaExpanded, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_LINE_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Line,
        curve: CurveKind::Monotone,
        show_dots: true,
        series,
        reference_lines: vec![ReferenceLine::new(200.0).with_label("SLA Target")],
        chart::Header { chart::Title { "GMV & SLA Telemetry" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_LINE_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Line, show_dots: true, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_SCATTER_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Scatter,
        series,
        chart::Header { chart::Title { "Latency Distribution (ms)" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_SCATTER_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Scatter, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_SPARKLINE_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Sparkline,
        series,
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_SPARKLINE_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Sparkline, series, chart::Canvas {} }";

const CODE_BAR_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Bar,
        series,
        chart::Header { chart::Title { "Regional Sales by Channel" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_BAR_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Bar, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_STACKED_BAR_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::StackedBar,
        series,
        chart::Header { chart::Title { "Stacked Revenue by Region" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_STACKED_BAR_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::StackedBar, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_HBAR_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::HorizontalBar,
        series,
        chart::Header { chart::Title { "Ranked Regional Output" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_HBAR_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::HorizontalBar, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_DIVERGING_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::DivergingBar,
        series,
        chart::Header { chart::Title { "Net Expansion vs. Churn ($k)" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_DIVERGING_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::DivergingBar, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_WATERFALL_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Waterfall,
        series,
        waterfall_totals: vec![0, 5],
        chart::Header { chart::Title { "Quarterly P&L Bridge ($k)" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_WATERFALL_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Waterfall, series, waterfall_totals: vec![0, 5], chart::Canvas {} chart::Tooltip {} }";

const CODE_DONUT_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Donut,
        series,
        inner_radius: 0.62,
        center_label: "100%".to_string(),
        center_sublabel: "Mix".to_string(),
        chart::Header { chart::Title { "Acquisition Channels" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_DONUT_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Donut, series, inner_radius: 0.62, chart::Canvas {} chart::Tooltip {} }";

const CODE_PIE_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Pie,
        series,
        chart::Header { chart::Title { "Traffic Share" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_PIE_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Pie, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_RADIAL_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::RadialBar,
        radial_semi: true,
        center_label: "84%".to_string(),
        center_sublabel: "Target".to_string(),
        series,
        chart::Header { chart::Title { "SLA Attainment Gauge" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_RADIAL_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::RadialBar, radial_semi: true, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_RADAR_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Radar,
        series,
        chart::Header { chart::Title { "Platform Capability Matrix" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_RADAR_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Radar, series, chart::Canvas {} chart::Tooltip {} }";

const CODE_CANDLE_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    chart::Root {
        kind: ChartKind::Candlestick,
        candles,
        candle_volumes: volumes,
        candle_style: CandleStyle::Candlestick,
        chart::Header { chart::Title { "ADRK / USD" } chart::Legend {} }
        chart::Canvas {}
        chart::Tooltip {}
    }
}"#;
const CODE_CANDLE_HEADLESS: &str = r"use adoreka_kit::prelude::*;
chart::Root { kind: ChartKind::Candlestick, candles, candle_volumes: volumes, chart::Canvas {} chart::Tooltip {} }";

const WM_SEARCH_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    world_map::Root {
        initial_projection: MapProjection::Globe,
        auto_rotate: false,
        pinned_callouts,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::CountryCard { placement: InspectorPlacement::TopRight }
        world_map::Tooltip {}
    }
}"#;
const WM_SEARCH_HEADLESS: &str = r"use adoreka_kit::prelude::*;
world_map::Root { initial_projection: MapProjection::Globe, auto_rotate: false, world_map::Canvas {} world_map::Tooltip {} }";

const WM_CHORO_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    world_map::Root {
        country_values: saas_arr_by_country(),
        choropleth_scale: ChoroplethScale::Log,
        auto_rotate: false,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::CountryCard { placement: InspectorPlacement::TopRight }
        world_map::Legend {}
        world_map::Tooltip {}
    }
}"#;
const WM_CHORO_HEADLESS: &str = r"use adoreka_kit::prelude::*;
world_map::Root { country_values, choropleth_scale: ChoroplethScale::Log, auto_rotate: false, world_map::Canvas {} world_map::Legend {} }";

const WM_MARKERS_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    world_map::Root {
        markers: edge_status_markers(),
        auto_rotate: false,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::Tooltip {}
    }
}"#;
const WM_MARKERS_HEADLESS: &str = r"use adoreka_kit::prelude::*;
world_map::Root { markers, auto_rotate: false, world_map::Canvas {} world_map::Tooltip {} }";

const WM_ROUTES_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    world_map::Root {
        initial_projection: MapProjection::Globe,
        routes: supply_chain_routes(false),
        auto_rotate: false,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::Tooltip {}
    }
}"#;
const WM_ROUTES_HEADLESS: &str = r"use adoreka_kit::prelude::*;
world_map::Root { initial_projection: MapProjection::Globe, routes, auto_rotate: false, world_map::Canvas {} }";

const WM_REGIONS_STYLED: &str = r#"use adoreka_kit::prelude::*;
div { class: "adoreka-styled",
    world_map::Root {
        show_country_labels: true,
        auto_rotate: false,
        world_map::Controls {}
        world_map::Canvas {}
        world_map::Legend {}
        world_map::Tooltip {}
    }
}"#;
const WM_REGIONS_HEADLESS: &str = r"use adoreka_kit::prelude::*;
world_map::Root { show_country_labels: true, auto_rotate: false, world_map::Canvas {} }";
