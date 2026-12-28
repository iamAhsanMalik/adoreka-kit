//! Regression tests for `NumberField` bounds/drafts and `use_animated_open` lifecycle.

use adoreka_headless::core::use_animated_open;
use adoreka_headless::number_field;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_after_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn number_field_unbounded_large_value_keeps_controls_enabled() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None, default_value: 5_000_000.0,
                    number_field::Group {
                        number_field::Decrement { "-" }
                        number_field::Input { aria_label: Some("Count".to_owned()) }
                        number_field::Increment { "+" }
                    }
                }
            }
        }),
        1,
    );
    assert!(html.contains("value=\"5000000\""), "expected raw large value in: {html}");
    assert!(html.contains("aria-valuenow=\"5000000\""), "expected aria-valuenow in: {html}");
    assert!(!html.contains("aria-valuemin"), "unexpected min bound in: {html}");
    assert!(!html.contains("aria-valuemax"), "unexpected max bound in: {html}");
    assert_eq!(
        html.matches("aria-disabled=\"false\"").count(),
        2,
        "expected both steppers enabled when unbounded: {html}"
    );
}

#[test]
fn number_field_upper_bound_only_clamps_without_fake_min() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None, max: -2_000_000.0, default_value: -1_000_000.0,
                    number_field::Group {
                        number_field::Decrement { "-" }
                        number_field::Input { aria_label: Some("Offset".to_owned()) }
                        number_field::Increment { "+" }
                    }
                }
            }
        }),
        1,
    );
    assert!(html.contains("value=\"-2000000\""), "expected clamped upper bound in: {html}");
    assert!(html.contains("aria-valuenow=\"-2000000\""), "expected aria-valuenow in: {html}");
    assert!(html.contains("aria-valuemax=\"-2000000\""), "expected aria-valuemax in: {html}");
    assert!(!html.contains("aria-valuemin"), "unexpected fake min bound in: {html}");
    assert!(
        html.contains("data-slot=\"number-field-increment\"")
            && html.contains("aria-disabled=\"true\""),
        "expected increment disabled at upper bound: {html}"
    );
    assert!(
        html.contains("data-slot=\"number-field-decrement\"")
            && html.contains("aria-disabled=\"false\""),
        "expected decrement enabled when min is unbounded: {html}"
    );
}

#[test]
fn number_field_nan_default_and_inverted_bounds_are_sanitized() {
    let nan_unbounded = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None, default_value: f64::NAN,
                    number_field::Group { number_field::Input {} }
                }
            }
        }),
        1,
    );
    assert!(!nan_unbounded.contains("NaN"), "must never emit NaN: {nan_unbounded}");
    assert!(nan_unbounded.contains("value=\"0\""), "expected fallback 0: {nan_unbounded}");

    let nan_min_only = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None, min: 10.0, default_value: f64::NAN,
                    number_field::Group { number_field::Input {} }
                }
            }
        }),
        1,
    );
    assert!(nan_min_only.contains("value=\"10\""), "expected min clamp for NaN: {nan_min_only}");
    assert!(nan_min_only.contains("aria-valuemin=\"10\""), "missing min attr: {nan_min_only}");
    assert!(!nan_min_only.contains("aria-valuemax"), "unexpected max attr: {nan_min_only}");

    let inverted = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None, min: 20.0, max: 5.0, default_value: 12.0,
                    number_field::Group { number_field::Input {} }
                }
            }
        }),
        1,
    );
    assert!(inverted.contains("aria-valuemin=\"5\""), "expected swapped min: {inverted}");
    assert!(inverted.contains("aria-valuemax=\"20\""), "expected swapped max: {inverted}");
    assert!(inverted.contains("value=\"12\""), "expected preserved in-range value: {inverted}");
}

#[test]
fn animated_open_ssr_lifecycle_renders_and_closes_cleanly() {
    #[component]
    fn Host(start_open: bool) -> Element {
        let open = use_signal(|| start_open);
        let anim = use_animated_open(open);
        rsx! {
            if anim.render() {
                div { "data-slot": "anim-panel", onmounted: move |e| anim.onmounted(e.data()), "Hi" }
            }
        }
    }

    let closed = render_after_ticks(VirtualDom::new(|| rsx! { Host { start_open: false } }), 2);
    assert!(!closed.contains("anim-panel"), "closed overlay should not render: {closed}");

    let opened = render_after_ticks(VirtualDom::new(|| rsx! { Host { start_open: true } }), 2);
    assert!(opened.contains("anim-panel"), "open overlay should render: {opened}");
}
