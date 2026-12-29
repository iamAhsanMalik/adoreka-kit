//! Pointer, capture, wheel, context-menu, and click interaction handlers for `world_map::Canvas`.

use std::cell::Cell;
use std::rc::Rc;

use adoreka_charts_core::world_map::{
    MapCamera, country_index_at_lon_lat, nearest_country, unproject_point,
};
use dioxus::html::geometry::WheelDelta;
use dioxus::prelude::*;

use crate::viewbox::ViewBoxTransform;

use super::super::context::{
    CountryClickEvent, MapClickEvent, MapContextMenuEvent, MapContextTarget, MarkerClickEvent,
    WorldMapContext, clamp_lat, wrap_lon,
};
use super::capture::{
    compute_cursor_zoom_camera, compute_drag_camera_delta, release_pointer_capture,
    set_pointer_capture, surface_dom_id, wheel_zoom_factor,
};
use super::hit_test::{hit_test_marker, hit_test_route_endpoint};
use super::hover::{update_hover_at, update_hover_client_if_moved};
use super::refresh_svg_rect;

#[derive(Clone, Copy)]
pub(super) struct MapPointerState {
    pub(super) ctx: WorldMapContext,
    pub(super) drag_anchor: Signal<Option<(f64, f64, f64, f64)>>,
    pub(super) last_drag_px: Signal<(f64, f64)>,
    pub(super) did_drag: Signal<bool>,
    pub(super) captured_pointer: Signal<Option<i32>>,
    pub(super) active_overlay_key: Signal<Option<String>>,
    pub(super) svg_rect: Signal<Option<(f64, f64, f64, f64)>>,
    pub(super) mounted_svg: Signal<Option<Rc<MountedData>>>,
}

pub(super) fn handle_wheel(
    evt: &WheelEvent,
    mut st: MapPointerState,
    wheel_rect_in_flight: &Rc<Cell<bool>>,
) {
    let mods = evt.modifiers();
    let allow = *st.ctx.wheel_zoom.peek() || mods.ctrl() || mods.meta();
    if !allow {
        if !wheel_rect_in_flight.get() {
            wheel_rect_in_flight.set(true);
            let in_flight = Rc::clone(wheel_rect_in_flight);
            let m_svg = st.mounted_svg;
            let svg_rect = st.svg_rect;
            spawn(async move {
                if let Some(data) = m_svg.peek().clone() {
                    refresh_svg_rect(&data, svg_rect).await;
                }
                in_flight.set(false);
            });
        }
        return;
    }
    let dy_px = match evt.delta() {
        WheelDelta::Pixels(v) => v.y,
        WheelDelta::Lines(v) => v.y * 16.0,
        WheelDelta::Pages(v) => v.y * 400.0,
    };
    if !dy_px.is_finite() || dy_px == 0.0 {
        return;
    }
    evt.prevent_default();
    st.ctx.cancel_fly_to();
    let factor = wheel_zoom_factor(dy_px);
    let sc = Rc::clone(&st.ctx.scene.peek());
    let old_cam = *st.ctx.camera.peek();
    let client = evt.client_coordinates();
    let coords = evt.element_coordinates();
    let tf = ViewBoxTransform::from_rect(*st.svg_rect.peek(), sc.width, sc.height);
    let (vx, vy) =
        if tf.valid { tf.client_to_viewbox(client.x, client.y) } else { (coords.x, coords.y) };
    let next_cam =
        compute_cursor_zoom_camera(old_cam, factor, vx, vy, sc.projection, sc.width, sc.height);
    st.ctx.set_camera(next_cam);
}

pub(super) fn handle_context_menu(evt: &MouseEvent, st: &MapPointerState) {
    let Some(cb) = st.ctx.on_context_menu else { return };
    evt.prevent_default();
    let client = evt.client_coordinates();
    let coords = evt.element_coordinates();
    let sc = Rc::clone(&st.ctx.scene.peek());
    let cam = *st.ctx.camera.peek();
    let tf = ViewBoxTransform::from_rect(*st.svg_rect.peek(), sc.width, sc.height);
    let (vx, vy) =
        if tf.valid { tf.client_to_viewbox(client.x, client.y) } else { (coords.x, coords.y) };
    let Some((lon, lat)) = unproject_point(vx, vy, sc.projection, cam, sc.width, sc.height) else {
        return;
    };
    let target = if let Some(m) = hit_test_marker(vx, vy, &sc.markers) {
        MapContextTarget::Marker { id: m.id.clone(), label: m.label.clone() }
    } else if let Some(route_id) =
        st.active_overlay_key.peek().as_deref().and_then(|k| k.strip_prefix("rt-"))
        && let Some(r) = sc.routes.iter().find(|r| r.id == route_id)
    {
        MapContextTarget::Route { id: r.id.clone(), label: r.label.clone() }
    } else if let Some(r) = hit_test_route_endpoint(vx, vy, &sc.routes) {
        MapContextTarget::Route { id: r.id.clone(), label: r.label.clone() }
    } else if let Some(gidx) = country_index_at_lon_lat(lon, lat)
        && let Some(country) = sc.countries.iter().find(|c| c.index == gidx)
    {
        MapContextTarget::Country { name: country.name.to_string(), value: country.value }
    } else {
        MapContextTarget::Ocean
    };
    cb.call(MapContextMenuEvent { client_x: client.x, client_y: client.y, lon, lat, target });
}

pub(super) fn handle_pointer_down(evt: &PointerEvent, mut st: MapPointerState) {
    if evt.trigger_button().is_some_and(|b| b != dioxus::html::input_data::MouseButton::Primary) {
        return;
    }
    st.ctx.cancel_fly_to();
    st.active_overlay_key.set(None);
    let pid = evt.pointer_id();
    set_pointer_capture(&surface_dom_id(&st.ctx), pid);
    st.captured_pointer.set(Some(pid));
    let pt = evt.client_coordinates();
    let c = *st.ctx.camera.peek();
    st.drag_anchor.set(Some((pt.x, pt.y, c.lon, c.lat)));
    st.last_drag_px.set((pt.x, pt.y));
    st.did_drag.set(false);
    st.ctx.is_dragging.set(true);
}

pub(super) fn handle_pointer_up(mut st: MapPointerState) {
    if let Some(pid) = st.captured_pointer.take() {
        release_pointer_capture(&surface_dom_id(&st.ctx), pid);
    }
    st.drag_anchor.set(None);
    st.ctx.is_dragging.set(false);
}

pub(super) fn handle_pointer_move(evt: &PointerEvent, mut st: MapPointerState) {
    let pt = evt.client_coordinates();
    if let Some((sx, sy, start_lon, start_lat)) = *st.drag_anchor.peek() {
        let (lx, ly) = *st.last_drag_px.peek();
        if (pt.x - lx).abs() < 1.5 && (pt.y - ly).abs() < 1.5 {
            return;
        }
        st.last_drag_px.set((pt.x, pt.y));
        let (dx, dy) = (pt.x - sx, pt.y - sy);
        if dx.abs() > 3.0 || dy.abs() > 3.0 {
            st.did_drag.set(true);
        }
        let sc = st.ctx.scene.peek();
        let (proj, sw, sh) = (sc.projection, sc.width, sc.height);
        drop(sc);
        let mut c = *st.ctx.camera.peek();
        let (dlon, dlat) =
            compute_drag_camera_delta(dx, dy, start_lat, c.zoom, proj, sw, sh, *st.svg_rect.peek());
        c.lon = wrap_lon(start_lon + dlon);
        c.lat = clamp_lat(start_lat + dlat);
        st.ctx.set_camera(c);
        return;
    }
    if !*st.ctx.show_country_on_hover.peek() {
        return;
    }
    let sc = Rc::clone(&st.ctx.scene.peek());
    let clear_ov = {
        let ov_ref = st.active_overlay_key.peek();
        if let Some(ov_key) = ov_ref.as_deref() {
            let exists =
                ov_key.strip_prefix("rt-").is_some_and(|id| sc.routes.iter().any(|r| r.id == id))
                    || ov_key
                        .strip_prefix("pc-")
                        .is_some_and(|code| sc.callouts.iter().any(|c| c.code == code));
            if exists {
                update_hover_client_if_moved(&mut st.ctx, pt.x, pt.y);
                return;
            }
            true
        } else {
            false
        }
    };
    if clear_ov {
        st.active_overlay_key.set(None);
    }
    let coords = evt.element_coordinates();
    let cam = *st.ctx.camera.peek();
    let tf = ViewBoxTransform::from_rect(*st.svg_rect.peek(), sc.width, sc.height);
    let (vx, vy) = if tf.valid { tf.client_to_viewbox(pt.x, pt.y) } else { (coords.x, coords.y) };
    update_hover_at(vx, vy, pt.x, pt.y, &sc, cam, &mut st.ctx);
}

pub(super) async fn handle_click_async(
    client: dioxus::html::geometry::ClientPoint,
    coords: dioxus::html::geometry::ElementPoint,
    click_sc: Rc<adoreka_charts_core::world_map::ProjectedWorldScene>,
    click_cam: MapCamera,
    st: &MapPointerState,
) {
    let mut st = *st;
    if *st.did_drag.peek() {
        st.did_drag.set(false);
        return;
    }
    if let Some(data) = st.mounted_svg.peek().clone() {
        refresh_svg_rect(&data, st.svg_rect).await;
    }
    let tf = ViewBoxTransform::from_rect(*st.svg_rect.peek(), click_sc.width, click_sc.height);
    let (vx, vy) =
        if tf.valid { tf.client_to_viewbox(client.x, client.y) } else { (coords.x, coords.y) };
    if let Some(m) = hit_test_marker(vx, vy, &click_sc.markers) {
        st.ctx.selected_marker.set(Some(m.id.clone()));
        if let Some(cb) = st.ctx.on_marker_click {
            cb.call(MarkerClickEvent {
                id: m.id.clone(),
                label: m.label.clone(),
                lon: m.lon,
                lat: m.lat,
                value: m.value,
                status: m.status,
                client_x: client.x,
                client_y: client.y,
            });
        }
        return;
    }
    if let Some((lon, lat)) =
        unproject_point(vx, vy, click_sc.projection, click_cam, click_sc.width, click_sc.height)
    {
        if let Some(gidx) = country_index_at_lon_lat(lon, lat)
            && let Some(country) = click_sc.countries.iter().find(|c| c.index == gidx)
        {
            let country_name = country.name;
            st.ctx.selected_marker.set(None);
            st.ctx.selected_country.set(Some(country_name.to_string()));
            if let Some(info) = st.ctx.country_info_peek(country_name) {
                let map_evt = MapClickEvent {
                    lon,
                    lat,
                    country: Some(info.clone()),
                    nearest_country: Some((info.name.clone(), 0.0)),
                };
                st.ctx.last_map_click.set(Some(map_evt.clone()));
                if let Some(cb) = st.ctx.on_country_click {
                    cb.call(CountryClickEvent { info, client_x: client.x, client_y: client.y });
                }
                if let Some(cb) = st.ctx.on_map_click {
                    cb.call(map_evt);
                }
            }
            return;
        }
        let nearest = nearest_country(lon, lat).map(|(n, d)| (n.to_string(), d));
        let map_evt = MapClickEvent { lon, lat, country: None, nearest_country: nearest };
        st.ctx.selected_country.set(None);
        st.ctx.selected_marker.set(None);
        st.ctx.last_map_click.set(Some(map_evt.clone()));
        if let Some(cb) = st.ctx.on_map_click {
            cb.call(map_evt);
        }
    }
}
