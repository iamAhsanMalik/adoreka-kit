//! Pointer, wheel, context-menu, and click interaction handlers for `world_map::Canvas`.

use std::cell::Cell;
use std::rc::Rc;

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::{
    country_index_at_lon_lat, iso2_to_flag, nearest_country, unproject_point,
};
use dioxus::prelude::*;

use crate::viewbox::ViewBoxTransform;

use super::super::context::{
    CountryClickEvent, HoveredMapTarget, MapClickEvent, MapContextMenuEvent, MapContextTarget,
    MarkerClickEvent, WorldMapContext,
};
use super::hit_test::{format_marker_hover_label, hit_test_marker, hit_test_route_endpoint};
use super::refresh_svg_rect;

#[derive(Clone, Copy)]
pub(super) struct MapPointerState {
    pub(super) ctx: WorldMapContext,
    pub(super) drag_anchor: Signal<Option<(f64, f64, f64, f64)>>,
    pub(super) last_drag_px: Signal<(f64, f64)>,
    pub(super) did_drag: Signal<bool>,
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
    evt.prevent_default();
    st.ctx.cancel_fly_to();
    let delta = evt.delta().strip_units().y;
    if delta < 0.0 {
        st.ctx.zoom_by(1.12);
    } else if delta > 0.0 {
        st.ctx.zoom_by(0.89);
    }
}

pub(super) fn handle_context_menu(evt: &MouseEvent, st: &MapPointerState) {
    let Some(cb) = st.ctx.on_context_menu else {
        return;
    };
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
    let active_ov = st.active_overlay_key.peek().clone();
    let target = if let Some(m) = hit_test_marker(vx, vy, &sc.markers) {
        MapContextTarget::Marker { id: m.id.clone(), label: m.label.clone() }
    } else if let Some(route_id) = active_ov.as_deref().and_then(|k| k.strip_prefix("rt-"))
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
    let pt = evt.client_coordinates();
    let c = *st.ctx.camera.peek();
    st.drag_anchor.set(Some((pt.x, pt.y, c.lon, c.lat)));
    st.last_drag_px.set((pt.x, pt.y));
    st.did_drag.set(false);
    st.ctx.is_dragging.set(true);
}

pub(super) fn handle_pointer_move(evt: &PointerEvent, mut st: MapPointerState) {
    let pt = evt.client_coordinates();
    if let Some((sx, sy, start_lon, start_lat)) = *st.drag_anchor.peek() {
        let (lx, ly) = *st.last_drag_px.peek();
        if (pt.x - lx).abs() < 1.5 && (pt.y - ly).abs() < 1.5 {
            return;
        }
        st.last_drag_px.set((pt.x, pt.y));
        let dx = pt.x - sx;
        let dy = pt.y - sy;
        if dx.abs() > 3.0 || dy.abs() > 3.0 {
            st.did_drag.set(true);
        }
        let mut c = *st.ctx.camera.peek();
        c.lon = (start_lon - dx * 0.35 + 180.0).rem_euclid(360.0) - 180.0;
        c.lat = (start_lat + dy * 0.25).clamp(-75.0, 75.0);
        st.ctx.set_camera(c);
        return;
    }
    if !*st.ctx.show_country_on_hover.peek() {
        return;
    }
    let sc = Rc::clone(&st.ctx.scene.peek());
    let ov_key_opt = st.active_overlay_key.peek().clone();
    if let Some(ov_key) = ov_key_opt {
        let still_exists =
            ov_key.strip_prefix("rt-").is_some_and(|id| sc.routes.iter().any(|r| r.id == id))
                || ov_key
                    .strip_prefix("pc-")
                    .is_some_and(|code| sc.callouts.iter().any(|c| c.code == code));
        if still_exists {
            let moved = (*st.ctx.hover_client.peek())
                .is_none_or(|(px, py)| (pt.x - px).abs() >= 1.0 || (pt.y - py).abs() >= 1.0);
            if moved {
                st.ctx.hover_client.set(Some((pt.x, pt.y)));
            }
            return;
        }
        st.active_overlay_key.set(None);
    }
    let coords = evt.element_coordinates();
    let cam = *st.ctx.camera.peek();
    let tf = ViewBoxTransform::from_rect(*st.svg_rect.peek(), sc.width, sc.height);
    let (vx, vy) = if tf.valid { tf.client_to_viewbox(pt.x, pt.y) } else { (coords.x, coords.y) };
    if let Some(m) = hit_test_marker(vx, vy, &sc.markers) {
        let lbl = format_marker_hover_label(m);
        st.ctx.set_hovered(
            Some(HoveredMapTarget::Marker {
                id: m.id.clone(),
                label: m.label.clone(),
                value: m.value,
                status: m.status,
            }),
            Some(lbl),
            Some((pt.x, pt.y)),
        );
        return;
    }
    if let Some(r) = hit_test_route_endpoint(vx, vy, &sc.routes) {
        let lbl = format!(
            "{} · {} km · {}° {} · {:.0}h ({})",
            r.label,
            format_number(r.distance_km),
            r.bearing_deg.round() as i64,
            r.compass,
            r.transit_hours,
            r.mode.as_str()
        );
        st.ctx.set_hovered(
            Some(HoveredMapTarget::Route {
                id: r.id.clone(),
                label: r.label.clone(),
                distance_km: r.distance_km,
            }),
            Some(lbl),
            Some((pt.x, pt.y)),
        );
        return;
    }
    if let Some((lon, lat)) = unproject_point(vx, vy, sc.projection, cam, sc.width, sc.height)
        && let Some(gidx) = country_index_at_lon_lat(lon, lat)
        && let Some(country) = sc.countries.iter().find(|c| c.index == gidx)
    {
        let flag = iso2_to_flag(country.iso2);
        let lbl = match country.value {
            Some(v) => format!("{flag} {} — {}", country.name, format_number(v)),
            None => format!("{flag} {}", country.name),
        };
        st.ctx.set_hovered(
            Some(HoveredMapTarget::Country {
                name: country.name.to_string(),
                iso2: country.iso2.to_string(),
                value: country.value,
            }),
            Some(lbl),
            Some((pt.x, pt.y)),
        );
    } else {
        st.ctx.clear_hover();
    }
}

pub(super) async fn handle_click_async(
    client: dioxus::html::geometry::ClientPoint,
    coords: dioxus::html::geometry::ElementPoint,
    click_sc: Rc<adoreka_charts_core::world_map::ProjectedWorldScene>,
    click_cam: adoreka_charts_core::world_map::MapCamera,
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
