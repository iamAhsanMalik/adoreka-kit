//! Multi-render `VirtualDom` reactivity and WAI-ARIA regression tests for PR #50.

use adoreka_headless::calendar::{self, CalendarDate};
use adoreka_headless::command_palette::{CommandItem, CommandPaletteFrame};
use adoreka_headless::media_lightbox::{LightboxItem, MediaLightbox};
use adoreka_headless::portal::{PortalIn, PortalOut, use_portal};
use adoreka_headless::qr_code::{QrErrorCorrection, QrShape, QrStatus};
use adoreka_headless::{
    alert_dialog, avatar, diff, drawer, meter, number_field, progress, qr_code,
};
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
fn progress_indicator_updates_reactively() {
    #[component]
    fn Host() -> Element {
        let mut val = use_signal(|| 20.0_f64);
        let mut max = use_signal(|| 100.0_f64);
        use_effect(move || {
            if *val.peek() < 50.0 {
                val.set(75.0);
                max.set(150.0);
            }
        });
        rsx! {
            progress::Root { value: Some(val()), max: max(), progress::Indicator {} }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("width: 50.00%;"), "expected updated indicator width in: {html}");
    assert!(html.contains("aria-valuemax=\"150\""), "expected updated aria-valuemax in: {html}");
}

#[test]
fn meter_value_and_indicator_update_reactively() {
    #[component]
    fn Host() -> Element {
        let mut val = use_signal(|| 10.0_f64);
        use_effect(move || {
            if *val.peek() < 50.0 {
                val.set(80.0);
            }
        });
        rsx! {
            meter::Root { value: val(), min: 0.0, max: 100.0,
                meter::Label { "Load" }
                meter::Value {}
                meter::Track { meter::Indicator {} }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains("80%"), "expected updated meter percentage text in: {html}");
    assert!(html.contains("width: 80.00%;"), "expected updated meter indicator width in: {html}");
}

#[test]
fn qr_code_updates_shape_and_status_reactively() {
    #[component]
    fn Host() -> Element {
        let mut shape = use_signal(|| QrShape::Square);
        let mut status = use_signal(|| QrStatus::Active);
        use_effect(move || {
            if *shape.peek() == QrShape::Square {
                shape.set(QrShape::Dots);
                status.set(QrStatus::Expired);
            }
        });
        rsx! {
            qr_code::Root {
                value: "https://example.com".to_owned(),
                level: QrErrorCorrection::High,
                shape: shape(),
                status: status(),
                qr_code::Frame {}
                qr_code::StatusOverlay { "Expired" }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(
        html.contains("<path ") && html.contains("a.5 .5 0 1 0"),
        "expected dot path arc in QR SVG: {html}"
    );
    assert!(
        html.contains("data-slot=\"qr-status-overlay\" data-status=\"expired\"")
            || html.contains("data-status=\"expired\""),
        "expected expired status overlay in: {html}"
    );
}

#[test]
fn diff_stats_update_reactively() {
    #[component]
    fn Host() -> Element {
        let mut modified = use_signal(|| "a\n".to_owned());
        use_effect(move || {
            if modified.peek().lines().count() == 1 {
                modified.set("a\nb\nc\n".to_owned());
            }
        });
        rsx! {
            diff::Root {
                original: "a\n".to_owned(),
                modified: modified(),
                mode: None,
                diff::Stats {}
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 6);
    assert!(html.contains("+2 -0"), "expected updated diff stats in: {html}");
}

#[test]
fn portal_swap_clears_previous_slot() {
    #[component]
    fn Host() -> Element {
        let first = use_portal();
        let second = use_portal();
        let mut target = use_signal(|| first);
        let mut swapped = use_signal(|| false);
        use_effect(move || {
            if !*swapped.peek() {
                swapped.set(true);
                target.set(second);
            }
        });
        rsx! {
            PortalIn { portal: target(), span { "moved-node" } }
            div { id: "slot-a", PortalOut { portal: first } }
            div { id: "slot-b", PortalOut { portal: second } }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert_eq!(
        html.matches("moved-node").count(),
        1,
        "expected moved-node rendered only in new portal slot: {html}"
    );
    assert!(html.contains("<div id=\"slot-a\"></div>"), "expected slot-a cleared: {html}");
    assert!(
        html.contains("<div id=\"slot-b\"><span>moved-node</span></div>"),
        "expected slot-b populated: {html}"
    );
}

#[test]
fn number_field_unbounded_default_avoids_extreme_bounds() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                number_field::Root { value: None,
                    number_field::Group {
                        number_field::Input { aria_label: Some("Quantity".to_owned()) }
                    }
                }
            }
        }),
        1,
    );
    assert!(!html.contains("aria-valuemin"), "unexpected min bound in: {html}");
    assert!(!html.contains("aria-valuemax"), "unexpected max bound in: {html}");
}

#[test]
fn calendar_outside_month_aria_label_uses_cell_date() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                calendar::Root { default_view: Some(CalendarDate::new(2026, 1, 1)),
                    calendar::Grid {}
                }
            }
        }),
        1,
    );
    assert!(html.contains("aria-label=\"31 December 2025\""), "expected Dec 2025 label in: {html}");
    assert!(html.contains("aria-label=\"1 January 2026\""), "expected Jan 2026 label in: {html}");
}

#[test]
fn drawer_and_alert_dialog_guard_aria_idrefs() {
    let drawer_bare = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                drawer::Root { open: Some(true),
                    drawer::Popup { p { "Body only" } }
                }
            }
        }),
        2,
    );
    assert!(!drawer_bare.contains("aria-labelledby"), "dangling drawer labelledby: {drawer_bare}");
    assert!(
        !drawer_bare.contains("aria-describedby"),
        "dangling drawer describedby: {drawer_bare}"
    );

    let drawer_full = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                drawer::Root { open: Some(true),
                    drawer::Popup {
                        drawer::Title { "Settings" }
                        drawer::Description { "Update preferences" }
                    }
                }
            }
        }),
        3,
    );
    assert!(drawer_full.contains("aria-labelledby"), "missing drawer labelledby: {drawer_full}");
    assert!(drawer_full.contains("aria-describedby"), "missing drawer describedby: {drawer_full}");

    let alert_bare = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                alert_dialog::Root { open: Some(true),
                    alert_dialog::Popup { p { "Confirm?" } }
                }
            }
        }),
        2,
    );
    assert!(!alert_bare.contains("aria-labelledby"), "dangling alert labelledby: {alert_bare}");
    assert!(!alert_bare.contains("aria-describedby"), "dangling alert describedby: {alert_bare}");

    let alert_full = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                alert_dialog::Root { open: Some(true),
                    alert_dialog::Popup {
                        alert_dialog::Title { "Delete item" }
                        alert_dialog::Description { "Cannot be undone" }
                    }
                }
            }
        }),
        3,
    );
    assert!(alert_full.contains("aria-labelledby"), "missing alert labelledby: {alert_full}");
    assert!(alert_full.contains("aria-describedby"), "missing alert describedby: {alert_full}");
}

#[test]
fn media_lightbox_empty_items_renders_empty() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! { MediaLightbox { open: true, items: Vec::<LightboxItem>::new() } }
        }),
        1,
    );
    assert!(html.is_empty(), "expected empty output for empty lightbox items, got: {html}");
}

#[test]
fn avatar_unsupported_status_stays_loading_and_command_palette_sets_activedescendant() {
    let av_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                avatar::Root {
                    avatar::Image { src: "/avatar.png".to_owned(), alt: "Ada".to_owned() }
                    avatar::Fallback { "AL" }
                }
            }
        }),
        3,
    );
    assert!(
        av_html.contains("data-state=\"loading\"")
            && av_html.contains("data-slot=\"avatar-fallback\""),
        "expected avatar to stay loading with fallback visible on non-WASM targets: {av_html}"
    );

    let cp_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                CommandPaletteFrame {
                    open: true,
                    items: vec![CommandItem::new("open", "Open file", "File")],
                }
            }
        }),
        1,
    );
    assert!(
        cp_html.contains("aria-activedescendant=\""),
        "expected aria-activedescendant in command palette: {cp_html}"
    );
    assert!(cp_html.contains("-opt-0\""), "expected option id in command palette: {cp_html}");
}
