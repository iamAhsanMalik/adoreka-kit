use super::*;

fn assert_approx(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "expected {expected}, got {actual}");
}

fn vp() -> Rect {
    Rect { x: 0.0, y: 0.0, width: 800.0, height: 600.0 }
}

#[test]
fn flips_bottom_to_top_when_near_bottom_edge() {
    let anchor = Rect { x: 300.0, y: 550.0, width: 100.0, height: 32.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 120.0 };
    let res = compute_floating_position(anchor, popup, vp(), FloatingOptions::default());
    assert_eq!(res.side, ContentSide::Top);
    assert_approx(res.y, 424.0);
    assert_approx(res.x, 270.0);
}

#[test]
fn flips_top_to_bottom_when_near_top_edge() {
    let anchor = Rect { x: 300.0, y: 12.0, width: 100.0, height: 32.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 120.0 };
    let opts = FloatingOptions { side: ContentSide::Top, ..FloatingOptions::default() };
    let res = compute_floating_position(anchor, popup, vp(), opts);
    assert_eq!(res.side, ContentSide::Bottom);
    assert_approx(res.y, 50.0);
}

#[test]
fn flips_left_to_right_when_near_left_edge() {
    let anchor = Rect { x: 10.0, y: 200.0, width: 80.0, height: 32.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 160.0, height: 60.0 };
    let opts = FloatingOptions { side: ContentSide::Left, ..FloatingOptions::default() };
    let res = compute_floating_position(anchor, popup, vp(), opts);
    assert_eq!(res.side, ContentSide::Right);
    assert_approx(res.x, 96.0);
}

#[test]
fn aligns_start_center_end_and_shifts_inside_viewport() {
    let anchor = Rect { x: 20.0, y: 100.0, width: 80.0, height: 30.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 200.0, height: 40.0 };
    let start = compute_floating_position(
        anchor,
        popup,
        vp(),
        FloatingOptions { align: ContentAlign::Start, ..FloatingOptions::default() },
    );
    assert_approx(start.x, 20.0);

    let end = compute_floating_position(
        anchor,
        popup,
        vp(),
        FloatingOptions { align: ContentAlign::End, ..FloatingOptions::default() },
    );
    assert_approx(end.x, 8.0);
}

#[test]
fn tiny_viewport_clamps_without_nan() {
    let tiny = Rect { x: 0.0, y: 0.0, width: 40.0, height: 40.0 };
    let anchor = Rect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 200.0, height: 200.0 };
    let res = compute_floating_position(anchor, popup, tiny, FloatingOptions::default());
    assert!(res.x.is_finite() && res.y.is_finite());
    assert_approx(res.x, 8.0);
    assert_approx(res.y, 8.0);
}

#[test]
fn flips_right_to_left_and_omits_z_index() {
    let anchor = Rect { x: 960.0, y: 100.0, width: 40.0, height: 32.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 120.0, height: 60.0 };
    let vp = Rect { x: 0.0, y: 0.0, width: 1024.0, height: 768.0 };
    let opts = FloatingOptions { side: ContentSide::Right, ..FloatingOptions::default() };
    let p = compute_floating_position(anchor, popup, vp, opts);
    assert_eq!(p.side, ContentSide::Left);
    assert!(!p.style.contains("z-index"));
}

#[test]
fn respects_flip_false_and_shift_false() {
    let anchor = Rect { x: 10.0, y: 740.0, width: 80.0, height: 24.0 };
    let popup = Rect { x: 0.0, y: 0.0, width: 200.0, height: 120.0 };
    let vp = Rect { x: 0.0, y: 0.0, width: 1024.0, height: 768.0 };
    let opts = FloatingOptions {
        side: ContentSide::Bottom,
        flip: false,
        shift: false,
        ..FloatingOptions::default()
    };
    let p = compute_floating_position(anchor, popup, vp, opts);
    assert_eq!(p.side, ContentSide::Bottom);
    assert!(p.y > 740.0);
}
