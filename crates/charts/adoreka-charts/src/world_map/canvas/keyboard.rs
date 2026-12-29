//! Keyboard navigation handler for `world_map::Canvas`:
//! - `+`/`=` and `-`/`_`: zoom in/out
//! - `Shift + Arrow`: pan camera longitude/latitude (`Shift + Home` resets view)
//! - `Arrow` / `Home` / `End`: step seamlessly through pinned callouts (if any) and all
//!   countries in deterministic name order using stable keys (no index drift on rotation/filter)
//! - `Enter` / `Space`: select, focus, and emit `on_country_click` for the active item
//! - `Escape`: clear hover and selection state

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::{COUNTRIES, country_geom_index, iso2_to_flag};
use dioxus::prelude::*;

use super::super::context::{
    CountryClickEvent, HoveredMapTarget, WorldMapContext, clamp_lat, wrap_lon,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ActiveNavKey {
    Callout(String),
    Country(&'static str),
}

enum NavItem {
    Callout { code: String, name: String, lon: f64, lat: f64, primary_metric: String },
    Country { name: &'static str, iso2: &'static str, value: Option<f64> },
}

impl NavItem {
    fn key(&self) -> ActiveNavKey {
        match self {
            Self::Callout { code, .. } => ActiveNavKey::Callout(code.clone()),
            Self::Country { name, .. } => ActiveNavKey::Country(name),
        }
    }
}

fn step_index(cur: Option<usize>, len: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
            Some(cur.map_or(0, |i| (i + 1) % len))
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => Some(match cur {
            Some(0) | None => len - 1,
            Some(i) => i.min(len).saturating_sub(1),
        }),
        Key::Named(NamedKey::Home) => Some(0),
        Key::Named(NamedKey::End) => Some(len - 1),
        _ => None,
    }
}

fn is_activate_key(key: &Key) -> bool {
    matches!(key, Key::Named(NamedKey::Enter)) || matches!(key, Key::Character(s) if s == " ")
}

fn build_nav_items(ctx: &WorldMapContext) -> Vec<NavItem> {
    let pins = ctx.pinned_callouts.peek();
    let values = ctx.country_values.peek();
    let mut items: Vec<NavItem> = Vec::with_capacity(pins.len() + COUNTRIES.len());
    for pin in pins.iter() {
        items.push(NavItem::Callout {
            code: pin.code.clone(),
            name: pin.name.clone(),
            lon: pin.lon,
            lat: pin.lat,
            primary_metric: pin.primary_metric.clone(),
        });
    }
    let mut countries: Vec<(&'static str, &'static str, Option<f64>)> = COUNTRIES
        .iter()
        .map(|c| {
            let val = values.get(c.name).copied().or_else(|| {
                let idx = country_geom_index(c.name)?;
                values.iter().find_map(|(k, &v)| (country_geom_index(k) == Some(idx)).then_some(v))
            });
            let iso2 =
                adoreka_charts_core::world_map::country_meta(c.name).map_or("—", |m| m.iso2);
            (c.name, iso2, val)
        })
        .collect();
    countries.sort_unstable_by(|a, b| a.0.cmp(b.0));
    for (name, iso2, value) in countries {
        items.push(NavItem::Country { name, iso2, value });
    }
    items
}

fn activate_country(ctx: &mut WorldMapContext, name: &str, lon_lat: Option<(f64, f64)>) {
    ctx.selected_marker.set(None);
    ctx.select_country(name.to_string());
    if let Some(info) = ctx.country_info_peek(name) {
        let (lon, lat) = lon_lat.unwrap_or((info.centroid_lon, info.centroid_lat));
        ctx.focus_country(lon, lat);
        if let Some(cb) = ctx.on_country_click {
            cb.call(CountryClickEvent { info, client_x: 0.0, client_y: 0.0 });
        }
    }
}

fn handle_shift_pan(evt: &KeyboardEvent, ctx: &mut WorldMapContext, key: &Key) -> bool {
    if !evt.modifiers().shift() {
        return false;
    }
    let mut cam = *ctx.camera.peek();
    match key {
        Key::Named(NamedKey::ArrowLeft) => {
            cam.lon = wrap_lon(cam.lon - 12.0);
        }
        Key::Named(NamedKey::ArrowRight) => {
            cam.lon = wrap_lon(cam.lon + 12.0);
        }
        Key::Named(NamedKey::ArrowUp) => {
            cam.lat = clamp_lat(cam.lat + 8.0);
        }
        Key::Named(NamedKey::ArrowDown) => {
            cam.lat = clamp_lat(cam.lat - 8.0);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            ctx.reset_view();
            return true;
        }
        _ => return false,
    }
    evt.prevent_default();
    ctx.cancel_fly_to();
    ctx.set_camera(cam);
    true
}

fn focus_nav_item(ctx: &mut WorldMapContext, item: &NavItem) {
    match item {
        NavItem::Callout { code, name, primary_metric, .. } => {
            let lbl = format!("{} {name} ({code}) — {primary_metric}", iso2_to_flag(code));
            ctx.set_hovered(
                Some(HoveredMapTarget::Callout {
                    name: name.clone(),
                    code: code.clone(),
                    primary_metric: primary_metric.clone(),
                }),
                Some(lbl),
                None,
            );
        }
        NavItem::Country { name, iso2, value } => {
            let flag = iso2_to_flag(iso2);
            let lbl = match value {
                Some(v) => format!("{flag} {name} — {}", format_number(*v)),
                None => format!("{flag} {name}"),
            };
            ctx.set_hovered(
                Some(HoveredMapTarget::Country {
                    name: (*name).to_string(),
                    iso2: (*iso2).to_string(),
                    value: *value,
                }),
                Some(lbl),
                None,
            );
        }
    }
}

pub(super) fn handle_map_keydown(
    evt: &KeyboardEvent,
    mut ctx: WorldMapContext,
    mut active_key: Signal<Option<ActiveNavKey>>,
) {
    let key = evt.key();
    match &key {
        Key::Character(s) if s == "+" || s == "=" => {
            evt.prevent_default();
            ctx.zoom_by(1.22);
            return;
        }
        Key::Character(s) if s == "-" || s == "_" => {
            evt.prevent_default();
            ctx.zoom_by(0.82);
            return;
        }
        Key::Named(NamedKey::Escape) => {
            let has_state = active_key.peek().is_some()
                || ctx.hovered_region.peek().is_some()
                || ctx.selected_country.peek().is_some()
                || ctx.selected_marker.peek().is_some();
            if has_state {
                evt.prevent_default();
                active_key.set(None);
                ctx.clear_hover();
                ctx.clear_selection();
            }
            return;
        }
        _ => {}
    }

    if handle_shift_pan(evt, &mut ctx, &key) {
        return;
    }

    let items = build_nav_items(&ctx);
    if items.is_empty() {
        return;
    }
    let cur_pos =
        active_key.peek().as_ref().and_then(|k| items.iter().position(|item| item.key() == *k));

    if is_activate_key(&key) {
        if let Some(pos) = cur_pos
            && let Some(item) = items.get(pos)
        {
            evt.prevent_default();
            match item {
                NavItem::Callout { name, lon, lat, .. } => {
                    activate_country(&mut ctx, name, Some((*lon, *lat)));
                }
                NavItem::Country { name, .. } => activate_country(&mut ctx, name, None),
            }
        } else {
            let hovered = ctx.hovered_target.peek().clone();
            if let Some(
                HoveredMapTarget::Country { name, .. } | HoveredMapTarget::Callout { name, .. },
            ) = hovered
            {
                evt.prevent_default();
                activate_country(&mut ctx, &name, None);
            }
        }
        return;
    }

    if let Some(idx) = step_index(cur_pos, items.len(), &key)
        && let Some(item) = items.get(idx)
    {
        evt.prevent_default();
        active_key.set(Some(item.key()));
        focus_nav_item(&mut ctx, item);
    }
}
