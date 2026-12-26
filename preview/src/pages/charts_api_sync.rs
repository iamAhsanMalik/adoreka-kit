//! API reference page with live 2-chart `chart::SyncGroup` interactive demo.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::tokens_a11y::CODE_SYNCGROUP;
use crate::charts_data::world_map_api::HOOKS_ROWS;

/// `SyncGroup` & Hooks API reference page with a live synchronized 2-chart stage.
#[component]
pub fn ChartsApiSyncPage() -> Element {
    let mut sync_enabled = use_signal(|| true);
    let enabled = *sync_enabled.read();

    let revenue = vec![ChartSeries::new(
        "Revenue ($k)",
        vec![
            DataPoint::new("Jan", 110.0),
            DataPoint::new("Feb", 138.0),
            DataPoint::new("Mar", 162.0),
            DataPoint::new("Apr", 195.0),
            DataPoint::new("May", 224.0),
            DataPoint::new("Jun", 268.0),
        ],
    )];
    let latency = vec![ChartSeries::new(
        "p95 Latency (ms)",
        vec![
            DataPoint::new("Jan", 58.0),
            DataPoint::new("Feb", 52.0),
            DataPoint::new("Mar", 49.0),
            DataPoint::new("Apr", 44.0),
            DataPoint::new("May", 41.0),
            DataPoint::new("Jun", 38.0),
        ],
    )];

    rsx! {
        section { id: "sync-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · API Reference",
                title: "SyncGroup & Hooks",
                description: "Coordinate hover and keyboard focus across sibling charts with zero boilerplate using chart::SyncGroup and typed context hooks.",
            }
            p { class: "dx-p",
                "Wrap any number of chart::Root instances inside chart::SyncGroup {{ enabled: true, .. }}. Hovering or stepping with arrow keys highlights the matching category across every sibling chart."
            }
        }

        section { id: "sync-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Live Synchronized Pair (2 chart::Root mounts)",
                code: CODE_SYNCGROUP,
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("SyncGroup"),
                        DemoControlButton { active: enabled, on_click: move |()| sync_enabled.set(true), label: "Sync: On" }
                        DemoControlButton { active: !enabled, on_click: move |()| sync_enabled.set(false), label: "Sync: Off" }
                    }
                }),
                chart::SyncGroup {
                    enabled,
                    div {
                        class: "adoreka-styled",
                        style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 1rem; width: 100%;",
                        chart::Root {
                            kind: ChartKind::Area,
                            height: 210.0,
                            series: revenue,
                            y_formatter: Some(ValueFormatter::new(|v| format!("${v:.0}k"))),
                            chart::Header { chart::Title { "Monthly Revenue" } }
                            chart::Canvas {}
                            chart::Tooltip {}
                        }
                        chart::Root {
                            kind: ChartKind::Line,
                            show_dots: true,
                            height: 210.0,
                            series: latency,
                            y_formatter: Some(ValueFormatter::new(|v| format!("{v:.0}ms"))),
                            chart::Header { chart::Title { "Edge p95 Latency" } }
                            chart::Canvas {}
                            chart::Tooltip {}
                        }
                    }
                }
            }
        }

        section { id: "sync-code", class: "dx-doc-section",
            h2 { class: "dx-h2", "Usage Example" }
            CodeBlock { title: "SyncGroup Example", code: CODE_SYNCGROUP }
        }

        section { id: "hooks-table", class: "dx-doc-section",
            h2 { class: "dx-h2", "Context Hooks & Export Helpers" }
            PartsTable { rows: HOOKS_ROWS }
        }
    }
}
