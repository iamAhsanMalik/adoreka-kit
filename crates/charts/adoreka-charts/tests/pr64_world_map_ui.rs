//! Regression tests for PR #64B (`WorldMap` UI, `Canvas2D` CSS parity, input, keyboard, a11y,
//! legend swatch alignment, `CountryCard::BottomLeft`, callout contrast, and label tiers).

use std::collections::HashMap;

use adoreka_charts::prelude::*;
use adoreka_charts_core::world_map::{
    ChoroplethScale, CountryLabelConfig, GeoLocation, MapCamera, MapMarker, MapProjection,
    MapRoute, MapTheme, MarkerStatus, PinnedCountryCallout, RouteMode,
};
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
fn css_enforces_world_map_touch_action_bottom_left_card_and_callout_contrast() {
    let css = include_str!("../assets/adoreka-charts.css");
    assert!(css.contains("@layer adoreka.tokens, adoreka.components;"));
    assert!(!css.to_ascii_lowercase().contains("!important"));
    assert!(css.contains("@media (prefers-reduced-motion: reduce)"));

    let canvas_rule = css
        .split(".adoreka-styled [data-world-map-canvas] {")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    assert!(
        canvas_rule.contains("touch-action: none;"),
        "world map canvas CSS must disable browser pan/zoom gestures: {canvas_rule}"
    );

    let bl_rule = css
        .split(r#".adoreka-styled [data-world-map-card][data-placement="bottom-left"] {"#)
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_default();
    assert!(bl_rule.contains("top: auto;"), "bottom-left must clear top: {bl_rule}");
    assert!(
        bl_rule.contains("inset-inline-end: auto;"),
        "bottom-left must clear inset-inline-end: {bl_rule}"
    );
    assert!(bl_rule.contains("bottom: 16px;"), "bottom-left must anchor bottom: {bl_rule}");
    assert!(
        bl_rule.contains("inset-inline-start: 16px;"),
        "bottom-left must anchor start: {bl_rule}"
    );

    assert!(css.contains(".adoreka-styled [data-world-map-overlay-svg]"));
    assert!(css.contains(".adoreka-styled [data-world-map-callout] rect"));
    assert!(css.contains(".adoreka-styled [data-world-map-callout] text"));
}

#[test]
fn world_map_defaults_auto_rotate_off_sets_touch_action_and_wires_a11y_table() {
    #[component]
    fn Host() -> Element {
        let callouts = vec![PinnedCountryCallout {
            name: "Malaysia".to_string(),
            code: "MY".to_string(),
            lon: 101.9,
            lat: 4.2,
            primary_metric: "$12M".to_string(),
            secondary_metric: Some("+8%".to_string()),
            color: Some("#38bdf8".to_string()),
        }];
        let routes = vec![
            MapRoute::new(
                "r-sin-lhr",
                GeoLocation::new("Singapore", 103.8, 1.3),
                GeoLocation::new("London", -0.1, 51.5),
            )
            .with_mode(RouteMode::Air)
            .with_label("SIN → LHR"),
        ];
        let markers = vec![
            MapMarker::new("m-tyo", "Tokyo", 139.7, 35.7)
                .with_value(500.0)
                .with_status(MarkerStatus::Healthy),
        ];
        let mut values = HashMap::new();
        values.insert("Japan".to_string(), 100.0);
        values.insert("Brazil".to_string(), 25.0);
        rsx! {
            world_map::Root {
                id: Some("pr64-base".to_string()),
                pinned_callouts: callouts,
                routes,
                markers,
                country_values: values,
                world_map::Controls {}
                world_map::Canvas {}
            }
        }
    }

    let html = render_with_effects(Host);
    let rot_btn = html.split(r#"data-map-control="auto-rotate""#).nth(1).unwrap_or_default();
    let rot_open = rot_btn.split('>').next().unwrap_or_default();
    assert!(
        rot_open.contains(r#"aria-pressed="false""#),
        "auto_rotate must default to false (WCAG 2.2.2): {rot_open}"
    );
    assert!(
        html.contains("touch-action:none;"),
        "world map surface must emit inline touch-action:none: {html}"
    );
    assert!(
        html.contains(r#"id="dx-map-svg-pr64-base""#),
        "SVG surface should emit deterministic id for pointer capture"
    );
    assert!(
        html.contains(r#"aria-describedby="dx-map-pr64-base-a11y""#)
            && html.contains(r#"id="dx-map-pr64-base-a11y""#),
        "canvas must link to accessible summary table"
    );
    assert!(html.contains("Malaysia (MY)") && html.contains("$12M"));
    assert!(html.contains("SIN → LHR"));
    assert!(html.contains("Tokyo"));
    assert!(html.contains("Japan") && html.contains("Brazil"));
}

#[test]
fn country_card_bottom_left_resets_opposite_edges_and_callout_uses_light_safe_contrast() {
    #[component]
    fn SeedSelected() -> Element {
        let mut ctx = world_map::use_world_map();
        use_hook(|| {
            ctx.select_country("Japan");
        });
        rsx! {}
    }

    #[component]
    fn BottomLeftHost() -> Element {
        let callouts = vec![PinnedCountryCallout {
            name: "Japan".to_string(),
            code: "JP".to_string(),
            lon: 138.2,
            lat: 36.2,
            primary_metric: "$42M".to_string(),
            secondary_metric: None,
            color: Some("#38bdf8".to_string()),
        }];
        rsx! {
            world_map::Root {
                id: Some("pr64-card".to_string()),
                initial_projection: MapProjection::Flat,
                pinned_callouts: callouts,
                world_map::Canvas {}
                world_map::CountryCard { placement: world_map::InspectorPlacement::BottomLeft }
                SeedSelected {}
            }
        }
    }

    let html = render_with_effects(BottomLeftHost);
    assert!(
        html.contains("position:absolute;top:auto;right:auto;bottom:12px;left:12px;z-index:20;"),
        "BottomLeft card must clear top/right inline to avoid horizontal stretch: {html}"
    );
    assert!(
        html.contains("var(--dx-chart-callout-bg, var(--dx-chart-surface, #ffffff))"),
        "callout background must be light-mode safe when headless: {html}"
    );
    assert!(
        html.contains("var(--dx-chart-callout-fg, var(--chart-text, #09090b))"),
        "callout text must have high-contrast fallback when headless: {html}"
    );
    assert!(
        html.contains("pointer-events:auto;cursor:pointer;"),
        "callout group must accept clicks without being blocked: {html}"
    );
    assert!(
        !html.contains("#111114"),
        "dark-only callout fallback #111114 must not remain in world_map output"
    );
}

#[test]
fn legend_swatches_align_with_linear_and_diverging_choropleth_fills() {
    #[component]
    fn LinearHost() -> Element {
        let mut values = HashMap::new();
        values.insert("Brazil".to_string(), 100.0);
        values.insert("Argentina".to_string(), 50.0);
        values.insert("Chile".to_string(), -10.0);
        values.insert("Peru".to_string(), 0.0);
        rsx! {
            world_map::Root {
                id: Some("pr64-leg".to_string()),
                initial_projection: MapProjection::Flat,
                choropleth_scale: ChoroplethScale::Linear,
                country_values: values,
                world_map::Canvas {}
                world_map::Legend {}
            }
        }
    }

    let html = render_with_effects(LinearHost);
    // Negative values auto-switch Linear -> diverging breaks [-100, -50, 0, 50, 100].
    assert!(
        html.contains(r#"data-map-legend-item="break-0""#) && html.contains("-100"),
        "missing diverging break-0 legend item: {html}"
    );
    assert!(
        html.contains("var(--dx-map-negative, #ef4444)"),
        "legend must render negative swatch color for diverging negative breaks: {html}"
    );
    assert!(
        html.contains("opacity:0.66;"),
        "50/100 break swatch must match rendered 0.50 intensity opacity (0.66): {html}"
    );
    assert!(
        html.contains(r#"data-choropleth-state="negative""#)
            && html.contains(r#"data-choropleth-state="zero""#)
            && html.contains(r#"data-choropleth-state="positive""#),
        "country paths must classify positive/negative/zero states consistently"
    );
}

#[test]
fn country_labels_use_zero_based_tier_sizes_and_theme_aware_halo() {
    #[component]
    fn LabelHost() -> Element {
        let cfg = CountryLabelConfig::default();
        rsx! {
            world_map::Root {
                id: Some("pr64-lbl".to_string()),
                initial_projection: MapProjection::Flat,
                initial_camera: MapCamera { lon: 10.0, lat: 20.0, zoom: 3.0 },
                initial_theme: MapTheme::Political,
                show_country_labels: true,
                country_label_config: cfg,
                world_map::Canvas {}
            }
        }
    }

    let html = render_with_effects(LabelHost);
    assert!(
        html.contains(r#"data-tier="0""#) && html.contains(r#"font-size="10.0""#),
        "tier 0 (major) country labels must render at 10.0px: {html}"
    );
    assert!(
        html.contains(r#"data-tier="1""#) && html.contains(r#"font-size="9.0""#),
        "tier 1 (medium) country labels must render at 9.0px: {html}"
    );
    assert!(
        html.contains("var(--dx-map-label-halo, rgba(15,23,42,0.86))"),
        "Political theme labels must include dark contrast halo: {html}"
    );
}

#[test]
fn camera_clamps_are_unified_across_focus_zoom_and_fly_to() {
    #[component]
    fn Probe() -> Element {
        let mut ctx = world_map::use_world_map();
        use_hook(|| {
            ctx.focus_country(190.0, 88.0);
            ctx.zoom_by(20.0);
            let cam_hi = *ctx.camera.peek();
            assert!((cam_hi.lon - (-170.0)).abs() < 1e-6);
            assert!((cam_hi.lat - 75.0).abs() < 1e-6, "focus_country must clamp lat to 75");
            assert!((cam_hi.zoom - 5.0).abs() < 1e-6);

            ctx.fly_to(MapCamera { lon: -195.0, lat: -88.0, zoom: 0.1 });
            let cam_lo = *ctx.camera.peek();
            assert!((cam_lo.lon - 165.0).abs() < 1e-6);
            assert!((cam_lo.lat - (-75.0)).abs() < 1e-6);
            assert!((cam_lo.zoom - 0.6).abs() < 1e-6);
        });
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        rsx! { world_map::Root { id: Some("pr64-clamp".to_string()), Probe {} } }
    }

    let _ = render_with_effects(Host);
}

#[test]
fn a11y_table_truncates_markers_and_choropleth_above_64_rows() {
    #[component]
    fn LargeHost() -> Element {
        let markers: Vec<MapMarker> = (0..70)
            .map(|i| MapMarker::new(format!("m-{i}"), format!("Node {i}"), f64::from(i), 10.0))
            .collect();
        let mut values = HashMap::new();
        for c in adoreka_charts_core::world_map::COUNTRIES.iter().take(70) {
            values.insert(c.name.to_string(), 100.0);
        }
        rsx! {
            world_map::Root {
                id: Some("pr64-cap".to_string()),
                markers,
                country_values: values,
                world_map::Canvas {}
            }
        }
    }

    let html = render_with_effects(LargeHost);
    assert!(html.contains("Showing first 64 of 70 markers."));
    assert!(html.contains("Showing top 64 of 70 country values."));
}
