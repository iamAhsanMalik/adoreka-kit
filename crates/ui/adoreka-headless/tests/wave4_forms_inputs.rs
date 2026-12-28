//! SSR and unit regression tests for Wave 4B forms, pickers, and feedback primitives.

use adoreka_headless::alert::{self, AlertVariant};
use adoreka_headless::empty_state::EmptyState;
use adoreka_headless::notifications::{NotificationItem, NotificationPopover};
use adoreka_headless::password_input::PasswordInput;
use adoreka_headless::questionnaire::{self, use_questionnaire};
use adoreka_headless::split_button::{SplitButton, SplitButtonItem};
use adoreka_headless::time_field::{self, TimeSegmentKind, TimeValue};
use adoreka_headless::{meter, otp_input, rating, search_field};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_with_effects(app: fn() -> Element, ticks: usize) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn alert_roles_match_severity() {
    let cases = [
        (AlertVariant::Destructive, r#"role="alert""#, r#"data-variant="destructive""#),
        (AlertVariant::Warning, r#"role="alert""#, r#"data-variant="warning""#),
        (AlertVariant::Default, r#"role="status""#, r#"data-variant="default""#),
        (AlertVariant::Info, r#"role="status""#, r#"data-variant="info""#),
        (AlertVariant::Success, r#"role="status""#, r#"data-variant="success""#),
    ];

    for (variant, expected_role, expected_variant) in cases {
        let html = dioxus_ssr::render_element(rsx! {
            alert::Root {
                variant,
                alert::Title { "Notice" }
                alert::Description { "Details" }
            }
        });
        assert!(
            html.contains(expected_role) && html.contains(expected_variant),
            "unexpected alert markup for {expected_variant}: {html}"
        );
    }
}

#[test]
fn rating_allow_half_always_emits_tab_stop() {
    #[component]
    fn ZeroHalf() -> Element {
        rsx! {
            rating::Root {
                default_value: 0.0,
                allow_half: true,
                max: 5,
                for i in 1..=5 {
                    rating::Item { value: i, "*" }
                }
            }
        }
    }

    #[component]
    fn MidHalf() -> Element {
        rsx! {
            rating::Root {
                default_value: 2.5,
                allow_half: true,
                max: 5,
                for i in 1..=5 {
                    rating::Item { value: i, "*" }
                }
            }
        }
    }

    for (name, app) in [("zero", ZeroHalf as fn() -> Element), ("half", MidHalf)] {
        let html = render_with_effects(app, 2);
        assert_eq!(
            html.matches(r#"tabindex="0""#).count(),
            1,
            "expected exactly one tabindex=0 stop for {name}: {html}"
        );
        assert_eq!(
            html.matches(r#"tabindex="-1""#).count(),
            4,
            "expected four tabindex=-1 items for {name}: {html}"
        );
    }
}

#[test]
fn meter_omits_dangling_labelledby_and_wires_when_mounted() {
    #[component]
    fn BareMeter() -> Element {
        rsx! {
            meter::Root {
                value: 42.0,
                meter::Value {}
                meter::Track { meter::Indicator {} }
            }
        }
    }

    let bare = render_with_effects(BareMeter, 3);
    assert!(!bare.contains("aria-labelledby"), "dangling labelledby found: {bare}");
    assert!(bare.contains(r#"role="meter""#), "missing meter role: {bare}");

    #[component]
    fn LabeledMeter() -> Element {
        rsx! {
            meter::Root {
                value: 60.0,
                style: "gap: 4px;",
                meter::Label { "CPU" }
                meter::Track { meter::Indicator { style: "opacity: 0.9;" } }
            }
        }
    }

    let labeled = render_with_effects(LabeledMeter, 3);
    assert!(labeled.contains("aria-labelledby=\""), "missing labelledby with label: {labeled}");
    assert!(
        labeled.contains("width: 60.00%; opacity: 0.9;"),
        "expected merged indicator style: {labeled}"
    );
    assert!(labeled.contains("gap: 4px;"), "expected forwarded root style: {labeled}");
}

#[test]
fn toggle_control_keeps_stable_label_with_aria_pressed() {
    let html = dioxus_ssr::render_element(rsx! {
        PasswordInput {
            placeholder: "Enter text",
            show_strength: true,
        }
    });
    assert!(html.contains(r#"aria-label="Show password""#), "missing stable label: {html}");
    assert!(html.contains(r#"aria-pressed="false""#), "missing aria-pressed=false: {html}");
    assert!(!html.contains("Hide value"), "should not swap aria-label text: {html}");
}

#[test]
fn otp_input_renders_safely_with_out_of_range_lengths() {
    #[component]
    fn EdgeOtp() -> Element {
        rsx! {
            otp_input::Root {
                default_value: "1234567890".to_string(),
                length: 0,
                otp_input::Group {
                    otp_input::Slot { index: 0 }
                    otp_input::Slot { index: 4 }
                }
            }
        }
    }

    let html = render_with_effects(EdgeOtp, 2);
    assert!(html.contains(r#"data-slot="otp-input""#), "missing otp root: {html}");
    assert_eq!(html.matches(r#"data-slot="otp-slot""#).count(), 2, "expected 2 slots: {html}");
    assert!(html.contains(r#"value="1""#), "expected first slot char preserved: {html}");
    assert!(html.contains(r#"value="""#), "expected out-of-range slot empty: {html}");
}

#[test]
fn time_field_normalizes_out_of_range_values() {
    let raw = TimeValue { hour: 25, minute: 75, second: 90 };
    assert_eq!(raw.normalize(), TimeValue { hour: 1, minute: 15, second: 30 });
    assert_eq!(TimeValue::new(26, 61, 62), TimeValue { hour: 2, minute: 1, second: 2 });

    #[component]
    fn RawTime() -> Element {
        rsx! {
            time_field::Root {
                default_value: TimeValue { hour: 25, minute: 75, second: 90 },
                hour_12: false,
                time_field::Segment { kind: TimeSegmentKind::Hour }
                time_field::Separator {}
                time_field::Segment { kind: TimeSegmentKind::Minute }
                time_field::Separator {}
                time_field::Segment { kind: TimeSegmentKind::Second }
            }
        }
    }

    let html = render_with_effects(RawTime, 2);
    assert!(html.contains(r#"aria-valuenow="1""#), "hour should normalize to 1: {html}");
    assert!(html.contains(r#"aria-valuenow="15""#), "minute should normalize to 15: {html}");
    assert!(html.contains(r#"aria-valuenow="30""#), "second should normalize to 30: {html}");
}

#[test]
fn search_field_omits_dangling_activedescendant_when_closed() {
    #[component]
    fn ClosedSearch() -> Element {
        rsx! {
            search_field::Root {
                search_field::Control {
                    search_field::Input {}
                }
                search_field::Dropdown {
                    search_field::Option { value: "a".to_string(), "Alpha" }
                    search_field::Option { value: "b".to_string(), "Beta" }
                }
            }
        }
    }

    let html = render_with_effects(ClosedSearch, 2);
    assert!(!html.contains("aria-activedescendant"), "dangling activedescendant: {html}");
    assert!(!html.contains("aria-controls="), "closed input should omit aria-controls: {html}");
    assert!(
        html.contains(r#"data-state="closed""#),
        "dropdown should reflect closed state: {html}"
    );
    assert!(html.contains("hidden"), "dropdown should be hidden when closed: {html}");
}

#[test]
fn split_button_notifications_questionnaire_and_empty_state_aria() {
    #[component]
    fn Probe() -> Element {
        let handle = use_questionnaire();
        let has_handle = handle.is_some();
        rsx! { span { "data-has-handle": "{has_handle}" } }
    }

    #[component]
    fn Bundle() -> Element {
        rsx! {
            SplitButton {
                label: "Save",
                items: vec![SplitButtonItem::new("copy", "Save copy")],
            }
            NotificationPopover {
                default_open: false,
                items: vec![NotificationItem::new("n1", "Hello", "Now")],
            }
            NotificationPopover {
                default_open: true,
                items: vec![NotificationItem::new("n2", "Update", "1m")],
            }
            questionnaire::Root {
                total_steps: 2,
                Probe {}
                questionnaire::Progress {}
                questionnaire::Step {
                    index: 0,
                    questionnaire::Question {
                        questionnaire::Option { value: "a".to_string(), "A" }
                        questionnaire::Option { value: "b".to_string(), "B" }
                    }
                    questionnaire::Question {
                        questionnaire::Option { value: "x".to_string(), "X" }
                    }
                }
            }
            EmptyState { title: "Empty", class: "custom-empty" }
        }
    }

    let html = render_with_effects(Bundle, 2);
    assert_eq!(
        html.matches("aria-controls=").count(),
        1,
        "only the open notification popover should emit aria-controls: {html}"
    );
    assert!(html.contains(r#"role="dialog""#), "open notification panel needs role=dialog: {html}");
    assert!(
        html.contains(r#"data-has-handle="true""#),
        "use_questionnaire must return Some: {html}"
    );
    assert!(
        html.contains(r#"aria-label="Questionnaire progress""#),
        "questionnaire progress needs aria-label: {html}"
    );
    assert!(html.contains(r#"class="custom-empty""#), "empty state must forward class: {html}");
    assert!(html.contains(r#"role="status""#), "empty state must emit status role: {html}");
}
