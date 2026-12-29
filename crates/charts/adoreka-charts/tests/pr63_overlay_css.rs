//! Regression tests for PR #63B: CSS `max-height` parity & `:focus-visible`, tooltip
//! `data-direction` / `children` / polar flip / viewport clamp, overlay `PeakCallout::kx/ky`
//! & polar hover feedback, `BrushSlider` `aria-valuetext` & CSS slot styles, SSR `Title`
//! `aria-labelledby`, polar legend interactivity, and `RadialBar` value formatting.

use adoreka_charts::prelude::*;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(root: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(root);
    dom.rebuild_in_place();
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn css_enforces_canvas_svg_max_height_parity_and_focus_visible_rules() {
    let css = include_str!("../assets/adoreka-charts.css");
    assert!(css.contains("@layer adoreka.tokens, adoreka.components;"));
    assert!(!css.to_ascii_lowercase().contains("!important"));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));
    assert!(css.contains(".adoreka-styled [data-chart-canvas-wrap] svg,"));
    assert!(css.contains(".adoreka-styled [data-chart-canvas-wrap] canvas,"));
    assert!(css.contains("max-height: 22rem;"));
    assert!(css.contains(".adoreka-styled [data-chart-canvas]:focus-visible"));
    assert!(css.contains(".adoreka-styled [data-chart-legend-item]:focus-visible"));
    assert!(css.contains(".adoreka-styled [data-chart-brush-reset]:focus-visible"));
    assert!(css.contains(r#"[data-tooltip-delta][data-direction="up"]"#));
    assert!(css.contains(r#"[data-tooltip-delta][data-direction="down"]"#));
    assert!(css.contains(".adoreka-styled [data-chart-brush-track]"));
    assert!(css.contains(".adoreka-styled [data-chart-brush-window]"));
    let wrap_rule = css
        .split(".adoreka-styled [data-chart-canvas-wrap] {")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    assert!(
        !wrap_rule.contains("overflow: hidden"),
        "canvas wrapper must not clip :focus-visible outline: {wrap_rule}"
    );
}

#[test]
fn tooltip_emits_data_direction_omits_display_block_and_uses_viewport_clamp() {
    #[component]
    fn SeedHover() -> Element {
        let mut ctx = chart::use_chart();
        use_hook(|| {
            ctx.set_hover(Some(HoverState {
                bucket_idx: 2,
                client_x: 420.0,
                client_y: 120.0,
                is_synced: false,
                is_selected: false,
            }));
        });
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        let series = vec![ChartSeries::new(
            "MRR",
            vec![
                DataPoint::new("Jan", 100.0),
                DataPoint::new("Feb", 80.0),
                DataPoint::new("Mar", 120.0),
            ],
        )];
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series,
                tooltip_mode: TooltipMode::Cursor,
                chart::Canvas {}
                chart::Tooltip {}
                SeedHover {}
            }
        }
    }

    let html = render_with_effects(Host);
    let tip = html.split("data-chart-tooltip").nth(1).unwrap_or_default();
    assert!(tip.contains(r#"data-tooltip-delta="up""#), "missing delta=up: {tip}");
    assert!(tip.contains(r#"data-direction="up""#), "missing data-direction=up: {tip}");
    assert!(!tip.contains("display:block"), "inline display:block clobbers flex: {tip}");
    assert!(!tip.contains("display:none"), "active tooltip must not have display:none: {tip}");
    assert!(!tip.contains("240px"), "hardcoded 240px clamp still present: {tip}");
    assert!(!tip.contains("160px"), "hardcoded 160px clamp still present: {tip}");
    assert!(tip.contains("calc(100vw - 100%"), "missing viewport-aware X clamp: {tip}");
    assert!(tip.contains("calc(100vh - 100%"), "missing viewport-aware Y clamp: {tip}");

    #[component]
    fn InactiveHost() -> Element {
        let series = vec![ChartSeries::new("Rev", vec![DataPoint::new("Jan", 10.0)])];
        rsx! { chart::Root { kind: ChartKind::Line, series, chart::Tooltip {} } }
    }
    let inactive = render_with_effects(InactiveHost);
    let i_tag = inactive.split("<div").find(|s| s.contains("data-chart-tooltip")).unwrap_or("");
    let i_open = i_tag.split('>').next().unwrap_or("");
    assert!(i_open.contains("hidden"), "inactive tooltip must emit hidden: {i_open}");
    assert!(!i_open.contains("display:none"), "inactive tooltip must not inline display:none");
}

#[test]
fn tooltip_flips_polar_slice_left_and_positions_custom_children() {
    #[component]
    fn SeedPolar() -> Element {
        let mut ctx = chart::use_chart();
        use_hook(|| {
            ctx.set_hover(Some(HoverState {
                bucket_idx: 0,
                client_x: 450.0,
                client_y: 120.0,
                is_synced: false,
                is_selected: false,
            }));
        });
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        // Slice 0 (Alpha, 40%) sits on the right half (-90 deg .. +54 deg).
        let series = vec![ChartSeries::new(
            "Share",
            vec![DataPoint::new("Alpha", 40.0), DataPoint::new("Beta", 60.0)],
        )];
        rsx! {
            chart::Root {
                kind: ChartKind::Pie,
                series,
                tooltip_mode: TooltipMode::Cursor,
                chart::Canvas {}
                chart::Tooltip {
                    span { "data-custom-body": "yes", "Custom Content" }
                }
                SeedPolar {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(html.contains(r#"data-custom-body="yes""#), "missing custom tooltip body: {html}");
    assert!(html.contains(r#"data-active="true""#), "custom tooltip missing data-active: {html}");
    assert!(html.contains(r#"role="tooltip""#), "custom tooltip missing role: {html}");
    assert!(
        html.contains("calc(450.0px - 100% - 14px)"),
        "polar right-side tooltip should flip left: {html}"
    );
    assert!(html.contains("data-chart-sr-live"), "custom tooltip missing sr-live region: {html}");
}

#[test]
fn overlay_honors_polar_peak_callout_elbow_contrast_and_hover_slice() {
    let html = render_with_effects(IdlePie);
    assert!(html.contains("data-chart-callout"), "missing idle peak callout: {html}");
    assert!(html.contains("<polyline"), "polar callout must use kx/ky polyline: {html}");
    assert!(
        html.contains("var(--dx-chart-callout-bg, var(--dx-chart-surface, #ffffff))"),
        "headless callout pill must not default to dark background: {html}"
    );
    assert!(
        html.contains("var(--dx-chart-callout-fg, var(--chart-text, #09090b))"),
        "headless callout text must have high-contrast default: {html}"
    );

    let hover_html = render_with_effects(HoveredPie);
    assert!(
        hover_html.contains(r#"data-part="hover-slice""#),
        "polar slice hover must render highlight arc: {hover_html}"
    );
}

#[component]
fn HoveredPie() -> Element {
    let series = vec![ChartSeries::new(
        "Mix",
        vec![DataPoint::new("Web", 70.0), DataPoint::new("Mobile", 30.0)],
    )];
    rsx! { chart::Root { kind: ChartKind::Pie, series, chart::Canvas {} SeedPieHover {} } }
}

#[component]
fn SeedPieHover() -> Element {
    let mut ctx = chart::use_chart();
    use_hook(|| {
        ctx.set_hover(Some(HoverState {
            bucket_idx: 0,
            client_x: 320.0,
            client_y: 120.0,
            is_synced: false,
            is_selected: false,
        }));
    });
    rsx! {}
}

#[component]
fn IdlePie() -> Element {
    let series = vec![ChartSeries::new(
        "Mix",
        vec![DataPoint::new("Web", 70.0), DataPoint::new("Mobile", 30.0)],
    )];
    rsx! { chart::Root { kind: ChartKind::Donut, series, show_callouts: true, chart::Canvas {} } }
}

#[test]
fn brush_slider_uses_human_valuetext_and_minimal_inline_styles() {
    #[component]
    fn Host() -> Element {
        let series = vec![ChartSeries::new(
            "Revenue",
            vec![
                DataPoint::new("Jan", 10.0),
                DataPoint::new("Feb", 20.0),
                DataPoint::new("Mar", 30.0),
                DataPoint::new("Apr", 40.0),
            ],
        )];
        let brush = use_signal(|| Some((2usize, 1usize)));
        rsx! {
            chart::Root {
                kind: ChartKind::Line,
                series,
                brush_enabled: true,
                brush_range: brush,
                chart::Canvas {}
                chart::BrushSlider {}
            }
        }
    }

    let html = render_with_effects(Host);
    assert!(
        html.contains(r#"aria-valuetext="Start: Feb (2 of 4)""#),
        "expected human-readable start label (normalized inverted range): {html}"
    );
    assert!(
        html.contains(r#"aria-valuetext="End: Mar (3 of 4)""#),
        "expected human-readable end label: {html}"
    );
    assert!(!html.contains("margin-bottom:6px"), "inline layout style leaked on track: {html}");
    assert!(!html.contains("flex:1;min-width:90px"), "inline layout style leaked on input: {html}");
}

#[test]
fn title_wires_aria_labelledby_on_first_ssr_pass() {
    #[component]
    fn Host() -> Element {
        let series = vec![ChartSeries::new(
            "Visits",
            vec![DataPoint::new("Mon", 5.0), DataPoint::new("Tue", 8.0)],
        )];
        rsx! {
            chart::Root {
                id: Some("pr63-title".to_string()),
                kind: ChartKind::Bar,
                series,
                chart::Header {
                    chart::Title { "Daily Visits" }
                }
                chart::Canvas {}
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { Host {} });
    assert!(
        html.contains(r#"id="dx-chart-title-pr63-title""#),
        "missing Title element id in SSR: {html}"
    );
    assert!(
        html.contains(r#"aria-labelledby="dx-chart-title-pr63-title""#),
        "missing aria-labelledby link on first SSR pass: {html}"
    );
}

#[test]
fn legend_handles_candlestick_to_pie_switch_interactive_polar_and_radial_units() {
    #[component]
    fn SwitchHost() -> Element {
        let mut kind = use_signal(|| ChartKind::Candlestick);
        let mut step = use_signal(|| 0usize);
        use_effect(move || {
            let cur = *step.read();
            if cur == 0 {
                step.set(1);
                kind.set(ChartKind::Line);
            } else if cur == 1 {
                step.set(2);
                kind.set(ChartKind::Pie);
            }
        });
        let series = vec![ChartSeries::new(
            "Metrics",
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

    let switch_html = render_with_effects(SwitchHost);
    assert!(
        switch_html.contains("<button") && switch_html.contains(r#"data-legend-kind="point""#),
        "polar legend should be interactive button after Candlestick -> Line -> Pie: {switch_html}"
    );
    assert!(
        switch_html.contains(r#"data-legend-static="true""#)
            && switch_html.contains(r#"aria-pressed="false""#),
        "polar legend button missing aria-pressed/static marker: {switch_html}"
    );

    #[component]
    fn RadialHost() -> Element {
        let series = vec![ChartSeries::new(
            "Latency",
            vec![DataPoint::new("API", 42.0), DataPoint::new("DB", 85.0)],
        )];
        rsx! {
            chart::Root {
                kind: ChartKind::RadialBar,
                series,
                y_formatter: Some(ValueFormatter::suffix(" ms")),
                chart::Legend {}
                chart::Canvas {}
            }
        }
    }

    let radial_html = render_with_effects(RadialHost);
    assert!(radial_html.contains("42 ms"), "missing formatted radial unit: {radial_html}");
    assert!(
        !radial_html.contains("42 ms%"),
        "RadialBar legend must not blindly append %: {radial_html}"
    );
}
