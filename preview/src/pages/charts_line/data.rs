//! Datasets and sparkline strip for the Line, Scatter & Sparkline documentation page.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;

#[component]
pub(super) fn SparklineStrip(tf: &'static str, cur_curve: CurveKind, show_dots: bool) -> Element {
    let cards = match tf {
        "1h" => [
            ("Requests / sec", "14.2k", vec![11.0, 12.4, 13.8, 12.9, 14.5, 14.2]),
            ("Error Rate", "0.18%", vec![0.42, 0.31, 0.25, 0.29, 0.20, 0.18]),
            ("Edge p95", "41 ms", vec![52.0, 49.0, 46.0, 44.0, 43.0, 41.0]),
        ],
        "7d" => [
            ("Requests / sec", "11.8k", vec![8.2, 9.5, 10.1, 11.4, 10.9, 11.8]),
            ("Error Rate", "0.24%", vec![0.38, 0.33, 0.29, 0.22, 0.26, 0.24]),
            ("Edge p95", "46 ms", vec![61.0, 58.0, 54.0, 49.0, 48.0, 46.0]),
        ],
        _ => [
            ("Requests / sec", "12.9k", vec![9.8, 10.6, 11.9, 13.1, 12.4, 12.9]),
            ("Error Rate", "0.21%", vec![0.35, 0.28, 0.24, 0.27, 0.22, 0.21]),
            ("Edge p95", "43 ms", vec![55.0, 52.0, 48.0, 45.0, 44.0, 43.0]),
        ],
    };
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 0.75rem;",
            for (label, kpi, vals) in cards {
                div {
                    key: "{label}",
                    style: "padding: 0.875rem; border: 1px solid var(--kit-border); border-radius: 8px; background: var(--kit-surface);",
                    div { style: "font-size: 0.75rem; color: var(--kit-fg-secondary);", "{label} ({tf})" }
                    div { style: "font-size: 1.25rem; font-weight: 700; margin-bottom: 0.375rem;", "{kpi}" }
                    chart::Root {
                        kind: ChartKind::Sparkline,
                        curve: cur_curve,
                        show_dots,
                        show_grid: false,
                        show_axes: false,
                        tooltip_mode: TooltipMode::Inline,
                        height: 72.0,
                        series: vec![ChartSeries::new(
                            label,
                            vals.into_iter().enumerate().map(|(i, v)| DataPoint::new(format!("T{i}"), v)).collect(),
                        )],
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }
    }
}

pub(super) fn line_series(
    kind: ChartKind,
    is_composed: bool,
    inject_gap: bool,
    use_dual: bool,
    linear_x: bool,
) -> Vec<ChartSeries> {
    if is_composed {
        return vec![
            ChartSeries::new(
                "Revenue ($k)",
                vec![
                    DataPoint::new("Q1", 120.0),
                    DataPoint::new("Q2", 168.0),
                    DataPoint::new("Q3", 152.0),
                    DataPoint::new("Q4", 214.0),
                ],
            )
            .with_kind(SeriesKind::Bar),
            ChartSeries::new(
                "Margin %",
                vec![
                    DataPoint::new("Q1", 21.0),
                    DataPoint::new("Q2", 26.0),
                    DataPoint::new("Q3", 24.0),
                    DataPoint::new("Q4", 31.0),
                ],
            )
            .with_kind(SeriesKind::Line)
            .with_y_axis(YAxisSide::Right),
            ChartSeries::new(
                "Milestones",
                vec![
                    DataPoint::new("Q1", 105.0),
                    DataPoint::new("Q2", 148.0),
                    DataPoint::new("Q3", 136.0),
                    DataPoint::new("Q4", 198.0),
                ],
            )
            .with_kind(SeriesKind::Scatter),
        ];
    }
    if kind == ChartKind::Scatter {
        let xs = if linear_x {
            ["10", "25", "40", "55", "72", "90"]
        } else {
            ["S1", "S2", "S3", "S4", "S5", "S6"]
        };
        return vec![
            ChartSeries::new(
                "Edge p95",
                xs.iter()
                    .zip([28.0, 42.0, 35.0, 68.0, 51.0, 74.0])
                    .map(|(x, y)| DataPoint::new(*x, y))
                    .collect(),
            ),
            ChartSeries::new(
                "Origin p95",
                xs.iter()
                    .zip([92.0, 118.0, 104.0, 146.0, 129.0, 158.0])
                    .map(|(x, y)| DataPoint::new(*x, y))
                    .collect(),
            ),
        ];
    }
    let mut out = vec![ChartSeries::new(
        "GMV ($k)",
        vec![
            DataPoint::new("Jan", 118.0),
            DataPoint::new("Feb", 136.0),
            DataPoint::new("Mar", 162.0),
            DataPoint::new("Apr", if inject_gap { f64::NAN } else { 154.0 }),
            DataPoint::new("May", 192.0),
            DataPoint::new("Jun", 228.0),
            DataPoint::new("Jul", 256.0),
        ],
    )];
    if use_dual {
        out.push(
            ChartSeries::new(
                "Conversion %",
                vec![
                    DataPoint::new("Jan", 24.0),
                    DataPoint::new("Feb", 28.0),
                    DataPoint::new("Mar", 31.0),
                    DataPoint::new("Apr", 29.0),
                    DataPoint::new("May", 36.0),
                    DataPoint::new("Jun", 41.0),
                    DataPoint::new("Jul", 44.0),
                ],
            )
            .with_y_axis(YAxisSide::Right),
        );
    }
    out
}
