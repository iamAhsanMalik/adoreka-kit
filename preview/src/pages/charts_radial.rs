//! Modular Charts Page 4: Donut, Pie, `RadialBar` & Radar with reactive center KPIs.

use adoreka_kit::prelude::*;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::snippets::chart_snippets;
use crate::docs_components::ChartReferenceSections;

/// All 4 polar variants: Donut, Pie, `RadialBar`, and Radar.
#[component]
pub fn ChartsRadialPage() -> Element {
    let mut mode = use_signal(|| "donut");
    let mut inner_r = use_signal(|| 0.62_f64);
    let mut semi = use_signal(|| true);
    let mut market = use_signal(|| "my");
    let mut env_mode = use_signal(|| "prod");
    let mut show_avg = use_signal(|| true);
    let mut focused_label = use_signal(|| None::<String>);
    let mut styled = use_signal(|| true);

    let cur = *mode.read();
    let radius = *inner_r.read();
    let is_semi = *semi.read();
    let cur_market = *market.read();
    let cur_env = *env_mode.read();
    let include_avg = *show_avg.read();
    let focused = focused_label.read().clone();
    let is_styled = *styled.read();
    let kind = match cur {
        "pie" => ChartKind::Pie,
        "radial" => ChartKind::RadialBar,
        "radar" => ChartKind::Radar,
        _ => ChartKind::Donut,
    };
    let (styled_code, headless_code) = chart_snippets(kind);

    let series = radial_series(kind, cur_market, cur_env, include_avg);
    let (center_label, center_sublabel) = match (&kind, focused.as_deref()) {
        (ChartKind::Donut, Some(lbl)) => (lbl.to_owned(), "Selected".to_owned()),
        (ChartKind::Donut, None) => ("100%".to_owned(), "Mix".to_owned()),
        (ChartKind::RadialBar, Some(lbl)) => (lbl.to_owned(), cur_env.to_uppercase()),
        (ChartKind::RadialBar, None) => (
            match cur_env {
                "staging" => "71%",
                "incident" => "48%",
                _ => "89%",
            }
            .to_owned(),
            "Target".to_owned(),
        ),
        _ => (String::new(), String::new()),
    };

    rsx! {
        section { id: "radial-overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Polar & Radial (4 variants)",
                title: "Donut, Pie, RadialBar & Radar",
                description: "Interactive slice selection with reactive Donut/RadialBar center KPIs, inner radius presets, 180°/360° gauge toggle, market/environment switchers, and Radar benchmark overlay.",
            }
        }

        section { id: "radial-live", class: "dx-doc-section",
            PreviewWindow {
                title: "Polar & Radial Stage",
                code: styled_code,
                headless_code: Some(headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Kind"),
                        DemoControlButton { active: cur == "donut", on_click: move |()| { mode.set("donut"); focused_label.set(None); }, label: "Donut" }
                        DemoControlButton { active: cur == "pie", on_click: move |()| { mode.set("pie"); focused_label.set(None); }, label: "Pie" }
                        DemoControlButton { active: cur == "radial", on_click: move |()| { mode.set("radial"); focused_label.set(None); }, label: "RadialBar" }
                        DemoControlButton { active: cur == "radar", on_click: move |()| { mode.set("radar"); focused_label.set(None); }, label: "Radar" }
                    }
                }),
                div { class: "ak-wm-pill-row", role: "group", "aria-label": "Polar options",
                    if kind == ChartKind::Donut {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if (radius - 0.48).abs() < 0.01 { "true" } else { "false" }, onclick: move |_| inner_r.set(0.48), "Radius 0.48" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if (radius - 0.62).abs() < 0.01 { "true" } else { "false" }, onclick: move |_| inner_r.set(0.62), "Radius 0.62" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if (radius - 0.76).abs() < 0.01 { "true" } else { "false" }, onclick: move |_| inner_r.set(0.76), "Radius 0.76" }
                        if focused.is_some() {
                            button { r#type: "button", class: "ak-wm-pill", onclick: move |_| focused_label.set(None), "Reset Center KPI" }
                        }
                    } else if kind == ChartKind::Pie {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_market == "my" { "true" } else { "false" }, onclick: move |_| market.set("my"), "Malaysia" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_market == "sg" { "true" } else { "false" }, onclick: move |_| market.set("sg"), "Singapore" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_market == "regional" { "true" } else { "false" }, onclick: move |_| market.set("regional"), "Regional" }
                    } else if kind == ChartKind::RadialBar {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if is_semi { "true" } else { "false" }, onclick: move |_| semi.set(true), "180° Semi" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if is_semi { "false" } else { "true" }, onclick: move |_| semi.set(false), "360° Full" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_env == "prod" { "true" } else { "false" }, onclick: move |_| env_mode.set("prod"), "Production" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_env == "staging" { "true" } else { "false" }, onclick: move |_| env_mode.set("staging"), "Staging" }
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if cur_env == "incident" { "true" } else { "false" }, onclick: move |_| env_mode.set("incident"), "Incident Sim" }
                    } else if kind == ChartKind::Radar {
                        button { r#type: "button", class: "ak-wm-pill", "aria-pressed": if include_avg { "true" } else { "false" }, onclick: move |_| show_avg.set(!include_avg), "+ Industry Avg" }
                    }
                    if let Some(lbl) = &focused {
                        span { style: "font-size: 0.75rem; color: var(--kit-fg-secondary); margin-inline-start: auto;", "Focused: {lbl}" }
                    }
                }
                div {
                    class: if is_styled { "adoreka-styled" } else { "" },
                    style: "width: 100%;",
                    chart::Root {
                        kind,
                        inner_radius: radius,
                        radial_semi: is_semi,
                        center_label,
                        center_sublabel,
                        series,
                        on_select: move |ev: ChartSelectEvent| focused_label.set(ev.label),
                        chart::Header {
                            chart::Title { "{kind:?} Stage" }
                            chart::Legend {}
                        }
                        chart::Canvas {}
                        chart::Tooltip {}
                    }
                }
            }
        }

        ChartReferenceSections {}
    }
}

fn radial_series(
    kind: ChartKind,
    market: &str,
    env_mode: &str,
    include_avg: bool,
) -> Vec<ChartSeries> {
    if kind == ChartKind::Radar {
        let mut s = vec![
            ChartSeries::new(
                "Adoreka Kit",
                vec![
                    DataPoint::new("Speed", 94.0),
                    DataPoint::new("A11y", 96.0),
                    DataPoint::new("Headless", 98.0),
                    DataPoint::new("WASM", 95.0),
                    DataPoint::new("Safety", 99.0),
                ],
            ),
            ChartSeries::new(
                "JS Wrapper",
                vec![
                    DataPoint::new("Speed", 68.0),
                    DataPoint::new("A11y", 72.0),
                    DataPoint::new("Headless", 58.0),
                    DataPoint::new("WASM", 45.0),
                    DataPoint::new("Safety", 62.0),
                ],
            ),
        ];
        if include_avg {
            s.push(ChartSeries::new(
                "Industry Avg",
                vec![
                    DataPoint::new("Speed", 74.0),
                    DataPoint::new("A11y", 76.0),
                    DataPoint::new("Headless", 66.0),
                    DataPoint::new("WASM", 58.0),
                    DataPoint::new("Safety", 71.0),
                ],
            ));
        }
        return s;
    }
    if kind == ChartKind::RadialBar {
        let vals = match env_mode {
            "staging" => [71.0, 64.0, 82.0],
            "incident" => [48.0, 39.0, 62.0],
            _ => [94.0, 89.0, 97.0],
        };
        return vec![ChartSeries::new(
            "Attainment",
            vec![
                DataPoint::new("Latency SLA", vals[0]),
                DataPoint::new("Uptime", vals[1]),
                DataPoint::new("A11y Gate", vals[2]),
            ],
        )];
    }
    let vals = match market {
        "sg" => [36.0, 34.0, 19.0, 11.0],
        "regional" => [29.0, 31.0, 24.0, 16.0],
        _ => [42.0, 28.0, 18.0, 12.0],
    };
    vec![ChartSeries::new(
        "Share",
        vec![
            DataPoint::new("Direct", vals[0]),
            DataPoint::new("Organic", vals[1]),
            DataPoint::new("Referral", vals[2]),
            DataPoint::new("Social", vals[3]),
        ],
    )]
}
