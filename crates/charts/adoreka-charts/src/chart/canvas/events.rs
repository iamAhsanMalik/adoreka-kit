//! Pointer, keyboard, brush-drag, and surface measurement handlers for `chart::Canvas`.

use std::rc::Rc;

use adoreka_charts_core::{HitMode, TooltipMode, hit_test_scene_index};
use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;

use crate::chart::context::{ChartContext, HoverState};
use crate::viewbox::ViewBoxTransform;

use super::capture::{
    compute_pan_delta, release_pointer_capture, set_pointer_capture, surface_dom_id,
    wheel_zoom_factor,
};

#[derive(Clone, Copy)]
pub(super) struct CanvasInputState {
    pub(super) ctx: ChartContext,
    pub(super) surface_rect: Signal<Option<(f64, f64, f64, f64)>>,
    pub(super) brush_anchor: Signal<Option<(f64, usize)>>,
    pub(super) pan_anchor: Signal<Option<(f64, usize, usize)>>,
    pub(super) did_brush_drag: Signal<bool>,
    pub(super) captured_pointer: Signal<Option<i32>>,
}

pub(super) fn release_active_capture(mut st: CanvasInputState) {
    let pid = *st.captured_pointer.peek();
    if let Some(pid) = pid {
        st.captured_pointer.set(None);
        release_pointer_capture(&surface_dom_id(&st.ctx), pid);
    }
}

pub(super) async fn refresh_surface_rect(
    data: &Rc<MountedData>,
    mut surface_rect: Signal<Option<(f64, f64, f64, f64)>>,
) {
    if let Ok(rect) = data.get_client_rect().await {
        let next = (rect.origin.x, rect.origin.y, rect.size.width, rect.size.height);
        let changed = match *surface_rect.peek() {
            Some((x, y, w, h)) => {
                (x - next.0).abs() > 0.5
                    || (y - next.1).abs() > 0.5
                    || (w - next.2).abs() > 0.5
                    || (h - next.3).abs() > 0.5
            }
            None => true,
        };
        if changed {
            surface_rect.set(Some(next));
        }
    }
}

pub(super) fn handle_keydown(evt: &KeyboardEvent, mut st: CanvasInputState) {
    let sc = Rc::clone(&st.ctx.scene.peek());
    let buckets = &sc.hit_buckets;
    if buckets.is_empty() {
        return;
    }
    let cur_idx = (*st.ctx.hover_bucket.peek())
        .map(|h| h.bucket_idx)
        .or(*st.ctx.selected_bucket.peek())
        .filter(|&i| i < buckets.len());

    let next_idx = match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
            evt.prevent_default();
            Some(cur_idx.map_or(0, |i| (i + 1) % buckets.len()))
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
            evt.prevent_default();
            Some(match cur_idx {
                Some(0) | None => buckets.len() - 1,
                Some(i) => i - 1,
            })
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            Some(0)
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            Some(buckets.len() - 1)
        }
        k if matches!(k, Key::Named(NamedKey::Enter))
            || matches!(k, Key::Character(ref s) if s == " ") =>
        {
            if let Some(idx) = cur_idx {
                evt.prevent_default();
                st.ctx.toggle_select_bucket(idx);
            }
            return;
        }
        Key::Named(NamedKey::Escape) => {
            let had_state = st.ctx.hover_bucket.peek().is_some()
                || st.ctx.selected_bucket.peek().is_some()
                || st.ctx.brush_range.peek().is_some()
                || st.brush_anchor.peek().is_some()
                || st.pan_anchor.peek().is_some()
                || st.ctx.brush_preview.peek().is_some();
            if had_state {
                evt.prevent_default();
                release_active_capture(st);
                st.brush_anchor.set(None);
                st.pan_anchor.set(None);
                st.did_brush_drag.set(false);
                if st.ctx.brush_preview.peek().is_some() {
                    st.ctx.brush_preview.set(None);
                }
                st.ctx.set_hover(None);
                st.ctx.clear_selection();
                st.ctx.reset_zoom();
            }
            return;
        }
        _ => return,
    };

    if let Some(idx) = next_idx {
        let Some(bucket) = buckets.get(idx) else {
            return;
        };
        let bx = bucket.x.unwrap_or(sc.width * 0.5);
        let by = bucket.y.unwrap_or(sc.height * 0.3);
        let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
        let (cx, cy) = if tf.valid {
            (tf.origin_x + tf.offset_x + bx * tf.scale, tf.origin_y + tf.offset_y + by * tf.scale)
        } else {
            (bx, by)
        };
        st.ctx.set_hover_with_source(
            Some(HoverState {
                bucket_idx: idx,
                client_x: cx,
                client_y: cy,
                is_synced: false,
                is_selected: false,
            }),
            true,
        );
    }
}

pub(super) fn handle_wheel(evt: &WheelEvent, mut st: CanvasInputState) {
    let mods = evt.modifiers();
    if !*st.ctx.brush_enabled.peek() || !(mods.ctrl() || mods.meta()) {
        return;
    }
    let sc = Rc::clone(&st.ctx.scene.peek());
    if !matches!(sc.hit_mode, HitMode::CartesianX | HitMode::Cartesian2D) {
        return;
    }
    let dy_px = match evt.delta() {
        WheelDelta::Pixels(p) => p.y,
        WheelDelta::Lines(l) => l.y * 16.0,
        WheelDelta::Pages(p) => p.y * 240.0,
    };
    if !dy_px.is_finite() || dy_px.abs() < f64::EPSILON {
        return;
    }
    evt.prevent_default();
    let coords = evt.element_coordinates();
    let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
    let (vx, _) = tf.element_to_viewbox(coords.x, coords.y);
    let ratio = ((vx - sc.plot_box.x) / sc.plot_box.w.max(1.0)).clamp(0.0, 1.0);
    st.ctx.zoom_brush_around_factor(ratio, wheel_zoom_factor(dy_px));
}

pub(super) fn handle_pointer_down(evt: &PointerEvent, mut st: CanvasInputState) {
    if evt.trigger_button().is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary) {
        return;
    }
    let sc = Rc::clone(&st.ctx.scene.peek());
    let coords = evt.element_coordinates();
    let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
    let (vx, vy) = tf.element_to_viewbox(coords.x, coords.y);
    st.did_brush_drag.set(false);
    if *st.ctx.brush_enabled.peek()
        && evt.modifiers().shift()
        && let Some((lo, hi)) = *st.ctx.brush_range.peek()
    {
        let pid = evt.data().pointer_id();
        st.captured_pointer.set(Some(pid));
        set_pointer_capture(&surface_dom_id(&st.ctx), pid);
        st.pan_anchor.set(Some((vx, lo, hi)));
        return;
    }
    if *st.ctx.brush_enabled.peek()
        && matches!(sc.hit_mode, HitMode::CartesianX | HitMode::Cartesian2D)
        && let Some(idx) = hit_test_scene_index(&sc, vx, vy)
    {
        let pid = evt.data().pointer_id();
        st.captured_pointer.set(Some(pid));
        set_pointer_capture(&surface_dom_id(&st.ctx), pid);
        let clamped_vx = vx.clamp(sc.plot_box.x, sc.plot_box.x + sc.plot_box.w);
        st.brush_anchor.set(Some((clamped_vx, idx)));
        return;
    }
    if let Some(idx) = hit_test_scene_index(&sc, vx, vy) {
        let client = evt.client_coordinates();
        st.ctx.set_hover(Some(HoverState {
            bucket_idx: idx,
            client_x: client.x,
            client_y: client.y,
            is_synced: false,
            is_selected: false,
        }));
    }
}

pub(super) fn handle_pointer_move(evt: &PointerEvent, mut st: CanvasInputState) {
    let sc = Rc::clone(&st.ctx.scene.peek());
    let coords = evt.element_coordinates();
    let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
    let (vx, vy) = tf.element_to_viewbox(coords.x, coords.y);

    if let Some((start_vx, start_lo, start_hi)) = *st.pan_anchor.peek() {
        let span_u = start_hi.saturating_sub(start_lo);
        let delta = compute_pan_delta(vx - start_vx, sc.plot_box.w, span_u);
        let total = st.ctx.raw_dataset_len();
        if total >= 2 {
            let max_idx = total - 1;
            let max_lo = max_idx.saturating_sub(span_u);
            let new_lo = start_lo.saturating_add_signed(delta).min(max_lo);
            let next = (new_lo, new_lo + span_u);
            if *st.ctx.brush_range.peek() != Some(next) {
                st.did_brush_drag.set(true);
                st.ctx.set_brush_range_raw(Some(next));
            }
        }
        return;
    }

    if let Some((start_vx, _)) = *st.brush_anchor.peek() {
        let clamped_vx = vx.clamp(sc.plot_box.x, sc.plot_box.x + sc.plot_box.w);
        if (clamped_vx - start_vx).abs() > 6.0 {
            st.did_brush_drag.set(true);
            let changed = (*st.ctx.brush_preview.peek())
                .is_none_or(|(_, prev_x)| (clamped_vx - prev_x).abs() >= 1.0);
            if changed {
                st.ctx.brush_preview.set(Some((start_vx, clamped_vx)));
            }
        }
        return;
    }

    if let Some(idx) = hit_test_scene_index(&sc, vx, vy) {
        let client = evt.client_coordinates();
        let same_bucket = (*st.ctx.hover_bucket.peek())
            .is_some_and(|h| !h.is_synced && !h.is_keyboard && h.bucket_idx == idx);
        if same_bucket {
            // Throttle pointer updates to >= 1px movement to avoid re-rendering overlays on sub-pixel jitter.
            if *st.ctx.tooltip_mode.peek() == TooltipMode::Cursor {
                let moved = (*st.ctx.hover_pointer.peek()).is_none_or(|(px, py)| {
                    (client.x - px).abs() >= 1.0 || (client.y - py).abs() >= 1.0
                });
                if moved {
                    st.ctx.hover_pointer.set(Some((client.x, client.y)));
                }
            }
            return;
        }
        st.ctx.set_hover(Some(HoverState {
            bucket_idx: idx,
            client_x: client.x,
            client_y: client.y,
            is_synced: false,
            is_selected: false,
        }));
    } else if st.ctx.hover_bucket.peek().is_some() {
        st.ctx.set_hover(None);
    }
}

pub(super) fn handle_pointer_up(evt: &PointerEvent, mut st: CanvasInputState) {
    release_active_capture(st);
    if st.pan_anchor.peek().is_some() {
        st.pan_anchor.set(None);
        return;
    }
    let anchor = *st.brush_anchor.peek();
    if let Some((start_vx, start_idx)) = anchor {
        st.brush_anchor.set(None);
        st.ctx.brush_preview.set(None);
        let sc = Rc::clone(&st.ctx.scene.peek());
        let coords = evt.element_coordinates();
        let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
        let (vx, vy) = tf.element_to_viewbox(coords.x, coords.y);
        let clamped_vx = vx.clamp(sc.plot_box.x, sc.plot_box.x + sc.plot_box.w);
        if (clamped_vx - start_vx).abs() > 6.0
            && let Some(end_idx) = hit_test_scene_index(&sc, clamped_vx, vy)
            && end_idx != start_idx
        {
            st.ctx.apply_brush_subrange(start_idx, end_idx);
        }
    }
}

pub(super) fn handle_click(evt: &MouseEvent, mut st: CanvasInputState) {
    if *st.did_brush_drag.peek() {
        st.did_brush_drag.set(false);
        return;
    }
    let sc = Rc::clone(&st.ctx.scene.peek());
    let coords = evt.element_coordinates();
    let tf = ViewBoxTransform::from_rect(*st.surface_rect.peek(), sc.width, sc.height);
    let (vx, vy) = tf.element_to_viewbox(coords.x, coords.y);
    if let Some(idx) = hit_test_scene_index(&sc, vx, vy) {
        st.ctx.toggle_select_bucket(idx);
    } else if st.ctx.selected_bucket.peek().is_some() {
        st.ctx.clear_selection();
    }
}
