//! Source-grounded API reference tables for `chart::*` primitives (all 16 `ChartKind`s).

use dx_docs_kit::prelude::{PartRow, PropRow};

use super::DataAttrRow;

/// Compound anatomy diagram for `chart::*`.
pub const CHART_ANATOMY: &str = r#"chart::SyncGroup {          // Optional cross-chart hover coordination
    chart::Root {           // Owns Memo<Rc<SceneIr>>, signals & ChartContext
        chart::Header {     // Optional layout wrapper for title + legend
            chart::Title { description: Some("..."), "Title" }
            chart::Legend {} // Interactive aria-pressed series toggles
        }
        chart::Canvas {}    // Static SVG/Canvas2D layer + isolated ChartHoverOverlay + a11y table
        chart::BrushSlider {} // Optional dual-range scrubber synced with brush_range
        chart::Empty {}     // Optional headless empty-state panel
        chart::Tooltip {}   // role="status" aria-live="polite" readout
    }
}"#;

/// All 16 `ChartKind` variants supported by `adoreka_kit::charts`.
pub const CHART_KINDS_TABLE: &[PartRow] = &[
    PartRow {
        name: "ChartKind::StackedArea",
        role: "Area",
        desc: "Cumulative stacked areas with seam-free reversed monotone cubics and peak callouts.",
    },
    PartRow {
        name: "ChartKind::Area",
        role: "Area",
        desc: "Single or multi-series translucent gradient area curves with NaN gap splitting.",
    },
    PartRow {
        name: "ChartKind::StackedAreaExpanded",
        role: "Area",
        desc: "100% normalized stacked area for channel mix and share trends.",
    },
    PartRow {
        name: "ChartKind::Bar",
        role: "Bar",
        desc: "Vertical grouped bars with value labels and zero baseline support.",
    },
    PartRow {
        name: "ChartKind::HorizontalBar",
        role: "Bar",
        desc: "Horizontal ranked bars ideal for leaderboards and long labels.",
    },
    PartRow {
        name: "ChartKind::StackedBar",
        role: "Bar",
        desc: "Stacked vertical columns for part-to-whole comparisons.",
    },
    PartRow {
        name: "ChartKind::DivergingBar",
        role: "Bar",
        desc: "Positive/negative split bars anchored on a zero baseline.",
    },
    PartRow {
        name: "ChartKind::Waterfall",
        role: "Bar / Financial",
        desc: "Cumulative P&L bridge chart with Increase/Decrease/Total semantics and step connectors.",
    },
    PartRow {
        name: "ChartKind::Line",
        role: "Line",
        desc: "Multi-series trend lines with Linear, Monotone, or Step curves and NaN gap splitting.",
    },
    PartRow {
        name: "ChartKind::Scatter",
        role: "Line",
        desc: "Category-indexed point distribution plot with hover highlights.",
    },
    PartRow {
        name: "ChartKind::Sparkline",
        role: "Line",
        desc: "Compact inline trendline with minimal chrome for dense KPI cards.",
    },
    PartRow {
        name: "ChartKind::Donut",
        role: "Radial",
        desc: "Ring chart with configurable inner_radius and center KPI label.",
    },
    PartRow {
        name: "ChartKind::Pie",
        role: "Radial",
        desc: "Classic proportional pie slices with point-level Legend toggles.",
    },
    PartRow {
        name: "ChartKind::RadialBar",
        role: "Radial",
        desc: "Concentric gauge rings supporting full or semi-circle arcs.",
    },
    PartRow {
        name: "ChartKind::Radar",
        role: "Polar / Multi-Axis",
        desc: "Polar spider web for multi-dimensional capability scoring.",
    },
    PartRow {
        name: "ChartKind::Candlestick",
        role: "Financial",
        desc: "OHLC candles or OHLC bars (CandleStyle::OhlcBar) with volume pane, Heikin-Ashi, and SMA/EMA/Bollinger overlays.",
    },
];

/// Compound component parts under `chart::*`.
pub const CHART_PARTS: &[PartRow] = &[
    PartRow {
        name: "chart::SyncGroup",
        role: "Context provider",
        desc: "Coordinates shared active_label across multiple sibling chart::Root instances.",
    },
    PartRow {
        name: "chart::Root",
        role: "<figure data-chart>",
        desc: "Compiles Memo<Rc<SceneIr>>, owns reactive props/signals, and provides ChartContext.",
    },
    PartRow {
        name: "chart::Header / Title",
        role: "<div> / <h3>",
        desc: "Optional header container and accessible heading with optional subtitle description.",
    },
    PartRow {
        name: "chart::Legend",
        role: "group / aria-pressed",
        desc: "Interactive toggle buttons for series (or slices on Pie/Donut/RadialBar); keeps >= 1 visible.",
    },
    PartRow {
        name: "chart::Canvas",
        role: "<svg role=\"img\" tabindex=\"0\">",
        desc: "Renders static SVG Scene IR, isolated ChartHoverOverlay, data-part hooks, and sr-only data table.",
    },
    PartRow {
        name: "chart::BrushSlider",
        role: "group / range inputs",
        desc: "Accessible dual-range scrubber synced with brush_range (hidden when brush_enabled is false); exposes aria-valuetext.",
    },
    PartRow {
        name: "chart::Empty",
        role: "status / data-chart-empty",
        desc: "Headless empty-state slot shown when the dataset is empty or force: true is passed.",
    },
    PartRow {
        name: "chart::Tooltip",
        role: "status / aria-live=polite",
        desc: "Headless active-point readout with category label, values, rank badge, % delta, and total.",
    },
];

/// Props reference for `chart::Root`.
pub const CHART_ROOT_PROPS: &[PropRow] = &[
    PropRow {
        name: "kind",
        ty: "ChartKind",
        default: "ChartKind::Bar",
        desc: "Selects one of the 16 chart geometries (StackedArea, Bar, Waterfall, Donut, Candlestick, Radar, etc.).",
    },
    PropRow {
        name: "series",
        ty: "ReadSignal<Vec<ChartSeries>>",
        default: "vec![]",
        desc: "Reactive dataset of named series and DataPoint values (non-finite values split gaps).",
    },
    PropRow {
        name: "candles / candle_style / candle_volumes",
        ty: "Vec<Candle> / CandleStyle / Vec<f64>",
        default: "vec![] / Candlestick / vec![]",
        desc: "OHLC financial dataset, Candlestick vs. OhlcBar style toggle, and synchronized lower volume pane.",
    },
    PropRow {
        name: "waterfall_totals",
        ty: "ReadSignal<Vec<usize>>",
        default: "vec![]",
        desc: "Zero-based indices in ChartKind::Waterfall rendered as subtotal/total bars anchored at 0.0.",
    },
    PropRow {
        name: "palette",
        ty: "Vec<String>",
        default: "DEFAULT_PALETTE",
        desc: "Custom color fallback palette applied when a series omits an explicit color.",
    },
    PropRow {
        name: "width / height",
        ty: "f64",
        default: "560.0 / 240.0",
        desc: "Logical SVG viewBox coordinate dimensions (scales fluidly via CSS).",
    },
    PropRow {
        name: "curve",
        ty: "CurveKind",
        default: "CurveKind::Monotone",
        desc: "Path interpolation for Line/Area (Linear, Monotone, Step).",
    },
    PropRow {
        name: "show_grid / show_axes",
        ty: "bool",
        default: "true / true",
        desc: "Toggles reference gridlines and X/Y axis ticks.",
    },
    PropRow {
        name: "show_values / show_dots",
        ty: "bool",
        default: "true / false",
        desc: "Shows direct inline value labels or line point markers.",
    },
    PropRow {
        name: "show_callouts",
        ty: "bool",
        default: "true",
        desc: "Annotates peak data points with collision-checked callout badges when idle.",
    },
    PropRow {
        name: "inner_radius / center_label / center_sublabel",
        ty: "f64 / String / String",
        default: "0.62 / \"\" / \"\"",
        desc: "Donut hole ratio [0.0..0.85] and center KPI readout for Donut and RadialBar.",
    },
    PropRow {
        name: "radial_semi",
        ty: "bool",
        default: "true",
        desc: "Renders RadialBar as a 180-degree semi-circle gauge instead of 360 degrees.",
    },
    PropRow {
        name: "max_points",
        ty: "Option<usize>",
        default: "None",
        desc: "Optional LTTB (Largest-Triangle-Three-Buckets) downsampling threshold for large series.",
    },
    PropRow {
        name: "tooltip_mode / tooltip_indicator",
        ty: "TooltipMode / TooltipIndicator",
        default: "Cursor / Dot",
        desc: "Controls tooltip positioning (Cursor, Pinned, Inline, Off) and swatch shape (Dot, Line, Dashed).",
    },
    PropRow {
        name: "renderer / canvas_threshold",
        ty: "RendererMode / usize",
        default: "Auto / 1500",
        desc: "Switches between crisp SVG and HiDPI HTML5 Canvas2D on wasm32 (SVG fallback on native/Blitz).",
    },
    PropRow {
        name: "y_scale / x_scale",
        ty: "AxisScale",
        default: "AxisScale::Linear",
        desc: "Supports Linear, Logarithmic (base-10), and Time/Calendar axis scales with automatic ticks.",
    },
    PropRow {
        name: "brush_enabled / on_brush",
        ty: "bool / Option<EventHandler<ChartBrushEvent>>",
        default: "false / None",
        desc: "Enables touch-safe horizontal drag-to-zoom subrange selection with double-click or reset_zoom().",
    },
    PropRow {
        name: "x_axis_title / y_axis_title / y2_axis_title",
        ty: "ReadSignal<Option<String>>",
        default: "None",
        desc: "Optional titles rendered along the X, primary Y, and secondary Y axes when show_axes is enabled.",
    },
    PropRow {
        name: "ChartSeries::with_kind / ReferenceLine::on_x_axis",
        ty: "SeriesKind / ReferenceAxis",
        default: "Line / ReferenceAxis::Y",
        desc: "Mix Bar, Area, Line, and Scatter marks in one composed chart (zero-anchoring Bars) and draw vertical X-axis lines/bands.",
    },
    PropRow {
        name: "on_hover / on_select",
        ty: "Option<EventHandler<...>>",
        default: "None",
        desc: "Fires structured ChartHoverEvent and sticky ChartSelectEvent payloads (Escape clears).",
    },
];

/// Semantic `data-*` attributes emitted by `chart::*`.
pub const CHART_DATA_ATTRS: &[DataAttrRow] = &[
    DataAttrRow {
        attr: "data-chart",
        values: "present",
        target: "chart::Root (<figure>)",
        desc: "Root container hook for card framing, borders, and surface background.",
    },
    DataAttrRow {
        attr: "data-kind",
        values: "\"stacked-area\" | \"bar\" | \"donut\" | ...",
        target: "chart::Root",
        desc: "Identifies the active ChartKind in kebab-case for kind-specific styling.",
    },
    DataAttrRow {
        attr: "data-part",
        values: "\"grid\" | \"mark\" | \"point\" | \"label\" | \"crosshair\" | \"hover-dot\"",
        target: "SVG primitives in Canvas",
        desc: "Targets individual SVG marks, gridlines, axis labels, and hover indicators headlessly.",
    },
    DataAttrRow {
        attr: "data-chart-legend-item",
        values: "data-hidden=\"true\" | \"false\"",
        target: "chart::Legend (<button>)",
        desc: "Reflects active/hidden visibility state of each legend series toggle.",
    },
    DataAttrRow {
        attr: "data-chart-tooltip",
        values: "data-active=\"true|false\", data-mode",
        target: "chart::Tooltip",
        desc: "Controls tooltip visibility and positioning by active state and TooltipMode.",
    },
    DataAttrRow {
        attr: "data-chart-a11y-table",
        values: "present",
        target: "chart::Canvas (<table>)",
        desc: "Visually-hidden semantic data table exposing all buckets to screen readers.",
    },
];
