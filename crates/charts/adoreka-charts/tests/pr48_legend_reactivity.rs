//! Regression test for `chart::Legend` dynamic `ChartKind` reactivity.

use adoreka_charts::prelude::*;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

#[test]
fn legend_updates_when_chart_kind_switches_from_line_to_pie() {
    #[component]
    fn Host() -> Element {
        let mut kind = use_signal(|| ChartKind::Line);
        let mut switched = use_signal(|| false);
        use_effect(move || {
            if !*switched.peek() {
                switched.set(true);
                kind.set(ChartKind::Pie);
            }
        });
        let series = vec![ChartSeries::new(
            "Revenue",
            vec![DataPoint::new("Alpha", 40.0), DataPoint::new("Beta", 60.0)],
        )];
        rsx! {
            chart::Root {
                kind,
                series,
                chart::Legend { show_single_series: true }
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains("data-legend-static=\"true\"") && html.contains("Alpha"),
        "expected point legend slices after Line -> Pie switch, got: {html}"
    );
}
