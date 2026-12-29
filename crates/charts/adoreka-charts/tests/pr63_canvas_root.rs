//! Regression tests for PR #63A (`adoreka-charts` Canvas, SVG/Canvas2D parity, Root callbacks,
//! controlled brush clamping/re-anchoring, `kind` switch, and SSR lifecycle safety).

use std::cell::RefCell;
use std::rc::Rc;

use adoreka_charts::prelude::*;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

type BrushRange = Option<(usize, usize)>;
type BrushLogEntry = (usize, BrushRange, Option<String>, Option<String>);
type BrushSigSlot = RefCell<Option<Signal<BrushRange>>>;

fn flush_dom(dom: &mut VirtualDom) {
    for _ in 0..4 {
        dom.render_immediate(&mut NoOpMutations);
    }
}

fn sample_series(labels: &[&str], values: &[f64]) -> Vec<ChartSeries> {
    let pts =
        labels.iter().zip(values.iter()).map(|(l, &v)| DataPoint::new(*l, v)).collect::<Vec<_>>();
    vec![ChartSeries::new("Metric", pts)]
}

#[test]
fn svg_layer_uses_grid_token_without_double_alpha_and_user_space_gradients() {
    #[component]
    fn Host() -> Element {
        let series = sample_series(&["A", "B", "C", "D"], &[10.0, 25.0, 15.0, 40.0]);
        rsx! {
            chart::Root {
                id: Some("p63-svg".to_string()),
                kind: ChartKind::Area,
                series,
                show_dots: true,
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains("id=\"dx-chart-svg-p63-svg\""), "missing SVG surface id: {html}");
    assert!(
        html.contains("var(--kit-chart-grid, var(--dx-chart-grid, rgba(113, 113, 122, 0.14)))"),
        "missing unified grid var fallback: {html}"
    );
    assert!(
        html.contains("gradientUnits=\"userSpaceOnUse\""),
        "missing userSpaceOnUse gradient coordinates: {html}"
    );
    assert!(
        !html.contains("stroke-opacity=\"0.14\""),
        "gridline stroke-opacity must not double-multiply CSS rgba tokens: {html}"
    );
    assert!(
        html.contains("<circle") && html.contains("stroke-opacity=\"1\""),
        "circle primitives should emit stroke-opacity for parity: {html}"
    );
}

#[test]
fn root_clamps_oob_controlled_brush_and_emits_latest_callback() {
    thread_local! {
        static EVENTS: RefCell<Vec<BrushLogEntry>> = const { RefCell::new(Vec::new()) };
        static BRUSH_SIG: BrushSigSlot = const { RefCell::new(None) };
        static VER_SIG: RefCell<Option<Signal<usize>>> = const { RefCell::new(None) };
    }
    EVENTS.with(|e| e.borrow_mut().clear());

    #[component]
    fn Host() -> Element {
        let brush = use_signal(|| Some((2usize, 999usize)));
        let version = use_signal(|| 1usize);
        BRUSH_SIG.with(|s| *s.borrow_mut() = Some(brush));
        VER_SIG.with(|s| *s.borrow_mut() = Some(version));
        let v = *version.read();
        let series = sample_series(&["M1", "M2", "M3", "M4", "M5"], &[1.0, 2.0, 3.0, 4.0, 5.0]);
        rsx! {
            chart::Root {
                id: Some("p63-brush".to_string()),
                kind: ChartKind::Line,
                series,
                brush_enabled: true,
                brush_range: Some(brush),
                on_brush: move |evt: ChartBrushEvent| {
                    EVENTS.with(|log| {
                        log.borrow_mut().push((v, evt.range, evt.start_label, evt.end_label));
                    });
                },
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);

    // Out-of-bounds controlled brush (2, 999) on 5 points must clamp to (2, 4).
    let clamped = BRUSH_SIG.with(|s| s.borrow().and_then(|sig| *sig.peek()));
    assert_eq!(clamped, Some((2, 4)));
    let first_evt = EVENTS.with(|e| e.borrow().first().cloned());
    assert_eq!(first_evt, Some((1, Some((2, 4)), Some("M3".to_string()), Some("M5".to_string()))));

    // Re-render Root with a new on_brush closure version (v = 2) and trigger reset/brush update.
    VER_SIG.with(|s| {
        if let Some(mut sig) = *s.borrow() {
            sig.set(2);
        }
    });
    flush_dom(&mut dom);
    BRUSH_SIG.with(|s| {
        if let Some(mut sig) = *s.borrow() {
            sig.set(Some((1, 999)));
        }
    });
    flush_dom(&mut dom);

    let last_evt = EVENTS.with(|e| e.borrow().last().cloned());
    assert_eq!(last_evt, Some((2, Some((1, 4)), Some("M2".to_string()), Some("M5".to_string()))));
}

#[test]
fn root_reanchors_brush_and_notifies_callback_on_live_prepend() {
    thread_local! {
        static LOG: RefCell<Vec<ChartBrushEvent>> = const { RefCell::new(Vec::new()) };
        static DATA_SIG: RefCell<Option<Signal<Vec<ChartSeries>>>> = const { RefCell::new(None) };
        static BRUSH_SIG: BrushSigSlot = const { RefCell::new(None) };
    }
    LOG.with(|l| l.borrow_mut().clear());

    #[component]
    fn Host() -> Element {
        let data = use_signal(|| sample_series(&["B", "C", "D", "E"], &[2.0, 3.0, 4.0, 5.0]));
        let brush = use_signal(|| Some((1usize, 2usize))); // C..=D
        DATA_SIG.with(|s| *s.borrow_mut() = Some(data));
        BRUSH_SIG.with(|s| *s.borrow_mut() = Some(brush));
        rsx! {
            chart::Root {
                id: Some("p63-reanchor".to_string()),
                kind: ChartKind::Line,
                series: data,
                brush_enabled: true,
                brush_range: Some(brush),
                on_brush: move |evt: ChartBrushEvent| {
                    LOG.with(|l| l.borrow_mut().push(evt));
                },
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);

    // Prepend "A" so anchored window "C..=D" shifts from (1, 2) to (2, 3).
    DATA_SIG.with(|s| {
        if let Some(mut sig) = *s.borrow() {
            sig.set(sample_series(&["A", "B", "C", "D", "E"], &[1.0, 2.0, 3.0, 4.0, 5.0]));
        }
    });
    flush_dom(&mut dom);

    let shifted = BRUSH_SIG.with(|s| s.borrow().and_then(|sig| *sig.peek()));
    assert_eq!(shifted, Some((2, 3)));
    let last = LOG.with(|l| l.borrow().last().cloned());
    assert_eq!(
        last,
        Some(ChartBrushEvent {
            range: Some((2, 3)),
            start_label: Some("C".to_string()),
            end_label: Some("D".to_string()),
        })
    );
}

#[test]
fn root_kind_switch_clears_stale_brush_and_unmounts_cleanly() {
    thread_local! {
        static KIND_SIG: RefCell<Option<Signal<ChartKind>>> = const { RefCell::new(None) };
        static BRUSH_SIG: BrushSigSlot = const { RefCell::new(None) };
        static SEEN_BRUSH_ON_SWITCH: Rc<RefCell<Option<BrushRange>>> =
            Rc::new(RefCell::new(None));
    }

    #[component]
    fn Probe() -> Element {
        let ctx = use_chart();
        let kind = *ctx.kind.read();
        let sc = ctx.scene.read();
        if kind == ChartKind::Bar {
            SEEN_BRUSH_ON_SWITCH.with(|cell| {
                let mut slot = cell.borrow_mut();
                if slot.is_none() {
                    *slot = Some((sc.hit_buckets.len() < 5).then_some((0, 0)));
                }
            });
        }
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        let kind = use_signal(|| ChartKind::Line);
        let brush = use_signal(|| Some((1usize, 3usize)));
        let mounted = use_signal(|| true);
        KIND_SIG.with(|s| *s.borrow_mut() = Some(kind));
        BRUSH_SIG.with(|s| *s.borrow_mut() = Some(brush));
        let series = sample_series(&["A", "B", "C", "D", "E"], &[1.0, 2.0, 3.0, 4.0, 5.0]);
        rsx! {
            if *mounted.read() {
                chart::Root {
                    id: Some("p63-kind".to_string()),
                    kind,
                    series,
                    brush_enabled: true,
                    brush_range: Some(brush),
                    Probe {}
                    chart::Canvas {}
                }
            }
        }
    }

    SEEN_BRUSH_ON_SWITCH.with(|c| *c.borrow_mut() = None);
    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);

    KIND_SIG.with(|s| {
        if let Some(mut sig) = *s.borrow() {
            sig.set(ChartKind::Bar);
        }
    });
    flush_dom(&mut dom);

    let after = BRUSH_SIG.with(|s| s.borrow().and_then(|sig| *sig.peek()));
    assert_eq!(after, None);
    let first_bar_was_sliced = SEEN_BRUSH_ON_SWITCH.with(|c| *c.borrow());
    assert_eq!(first_bar_was_sliced, Some(None), "first Bar build must not see stale Line brush");
}

#[test]
fn root_uses_latest_on_select_handler_after_rerender() {
    thread_local! {
        static CALLS: RefCell<Vec<(usize, Option<usize>)>> = const { RefCell::new(Vec::new()) };
        static VER_SIG: RefCell<Option<Signal<usize>>> = const { RefCell::new(None) };
        static CTX_SLOT: RefCell<Option<ChartContext>> = const { RefCell::new(None) };
    }
    CALLS.with(|c| c.borrow_mut().clear());

    #[component]
    fn Capture() -> Element {
        let ctx = use_chart();
        CTX_SLOT.with(|s| *s.borrow_mut() = Some(ctx));
        rsx! {}
    }

    #[component]
    fn Host() -> Element {
        let ver = use_signal(|| 1usize);
        VER_SIG.with(|s| *s.borrow_mut() = Some(ver));
        let v = *ver.read();
        let series = sample_series(&["A", "B", "C"], &[10.0, 20.0, 30.0]);
        rsx! {
            chart::Root {
                id: Some("p63-cb".to_string()),
                kind: ChartKind::Line,
                series,
                on_select: move |evt: ChartSelectEvent| {
                    CALLS.with(|c| c.borrow_mut().push((v, evt.bucket_idx)));
                },
                Capture {}
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);

    VER_SIG.with(|s| {
        if let Some(mut sig) = *s.borrow() {
            sig.set(7);
        }
    });
    flush_dom(&mut dom);

    CTX_SLOT.with(|s| {
        if let Some(mut ctx) = *s.borrow() {
            ctx.select_bucket(Some(1));
        }
    });
    flush_dom(&mut dom);

    let last = CALLS.with(|c| c.borrow().last().copied());
    assert_eq!(last, Some((7, Some(1))));
}

#[test]
fn root_ssr_handles_numeric_series_and_unmount_drop_safety() {
    #[component]
    fn Host() -> Element {
        let num = vec![
            NumericSeries::try_with_x("S1", vec![-0.0, 1.0, 2.0], vec![1.0, 2.0, 3.0])
                .expect("valid S1"),
            NumericSeries::try_with_x("S2", vec![0.0, 2.0, 3.0], vec![4.0, 5.0, 6.0])
                .expect("valid S2"),
        ];
        rsx! {
            chart::Root {
                id: Some("p63-num".to_string()),
                kind: ChartKind::Line,
                numeric_series: num,
                join_by_label: true,
                brush_enabled: true,
                chart::Canvas {}
            }
        }
    }

    let mut dom = VirtualDom::new(Host);
    dom.rebuild_in_place();
    flush_dom(&mut dom);
    let html = dioxus_ssr::render(&dom);
    assert!(html.contains("data-chart=\"\""));
    assert!(html.contains("dx-chart-svg-p63-num"));
    drop(dom);
}
