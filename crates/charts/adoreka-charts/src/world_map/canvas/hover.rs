//! Zero-churn hover resolution for `world_map::Canvas` (skips string allocations when target is unchanged).

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::{
    MapCamera, ProjectedWorldScene, country_index_at_lon_lat, iso2_to_flag, unproject_point,
};
use dioxus::prelude::{ReadableExt, WritableExt};

use super::super::context::{HoveredMapTarget, WorldMapContext};
use super::hit_test::{format_marker_hover_label, hit_test_marker, hit_test_route_endpoint};

pub(super) fn update_hover_client_if_moved(ctx: &mut WorldMapContext, x: f64, y: f64) {
    let moved = (*ctx.hover_client.peek())
        .is_none_or(|(px, py)| (x - px).abs() >= 1.0 || (y - py).abs() >= 1.0);
    if moved {
        ctx.hover_client.set(Some((x, y)));
    }
}

pub(super) fn update_hover_at(
    vx: f64,
    vy: f64,
    cx: f64,
    cy: f64,
    sc: &ProjectedWorldScene,
    cam: MapCamera,
    ctx: &mut WorldMapContext,
) {
    if let Some(m) = hit_test_marker(vx, vy, &sc.markers) {
        let same = matches!(
            ctx.hovered_target.peek().as_ref(),
            Some(HoveredMapTarget::Marker { id, value, status, .. })
                if id == &m.id
                    && value.map(f64::to_bits) == m.value.map(f64::to_bits)
                    && *status == m.status
        );
        if same {
            update_hover_client_if_moved(ctx, cx, cy);
        } else {
            let lbl = format_marker_hover_label(m);
            ctx.set_hovered(
                Some(HoveredMapTarget::Marker {
                    id: m.id.clone(),
                    label: m.label.clone(),
                    value: m.value,
                    status: m.status,
                }),
                Some(lbl),
                Some((cx, cy)),
            );
        }
        return;
    }
    if let Some(r) = hit_test_route_endpoint(vx, vy, &sc.routes) {
        let same = matches!(
            ctx.hovered_target.peek().as_ref(),
            Some(HoveredMapTarget::Route { id, .. }) if id == &r.id
        );
        if same {
            update_hover_client_if_moved(ctx, cx, cy);
        } else {
            let lbl = format!(
                "{} · {} km · {}° {} · {:.0}h ({})",
                r.label,
                format_number(r.distance_km),
                r.bearing_deg.round() as i64,
                r.compass,
                r.transit_hours,
                r.mode.as_str()
            );
            ctx.set_hovered(
                Some(HoveredMapTarget::Route {
                    id: r.id.clone(),
                    label: r.label.clone(),
                    distance_km: r.distance_km,
                }),
                Some(lbl),
                Some((cx, cy)),
            );
        }
        return;
    }
    if let Some((lon, lat)) = unproject_point(vx, vy, sc.projection, cam, sc.width, sc.height)
        && let Some(gidx) = country_index_at_lon_lat(lon, lat)
        && let Some(country) = sc.countries.iter().find(|c| c.index == gidx)
    {
        let same = matches!(
            ctx.hovered_target.peek().as_ref(),
            Some(HoveredMapTarget::Country { name, value, .. })
                if name == country.name
                    && value.map(f64::to_bits) == country.value.map(f64::to_bits)
        );
        if same {
            update_hover_client_if_moved(ctx, cx, cy);
        } else {
            let flag = iso2_to_flag(country.iso2);
            let lbl = match country.value {
                Some(v) => format!("{flag} {} — {}", country.name, format_number(v)),
                None => format!("{flag} {}", country.name),
            };
            ctx.set_hovered(
                Some(HoveredMapTarget::Country {
                    name: country.name.to_string(),
                    iso2: country.iso2.to_string(),
                    value: country.value,
                }),
                Some(lbl),
                Some((cx, cy)),
            );
        }
    } else {
        ctx.clear_hover();
    }
}
