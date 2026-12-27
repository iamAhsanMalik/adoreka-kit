//! Interactive Search & Compare controls using `use_world_map()` + geodesic telemetry.

use std::collections::HashMap;

use adoreka_kit::prelude::*;
use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

/// Quick preset comparison trios (`(label, [name; 3])`).
pub const COMPARE_PRESETS: &[(&str, [&str; 3])] = &[
    ("MY · SG · ID", ["Malaysia", "Singapore", "Indonesia"]),
    ("US · CN · DE", ["United States of America", "China", "Germany"]),
    ("UK · JP · BR", ["United Kingdom", "Japan", "Brazil"]),
];

/// Builds great-circle comparison arcs connecting the selected comparison countries.
pub fn compare_arcs(names: &[String]) -> Vec<MapRoute> {
    let mut out = Vec::new();
    for pair in names.windows(2) {
        if let (Some(a_name), Some(b_name)) = (pair.first(), pair.get(1))
            && let (Some(a), Some(b)) = (country_center(a_name), country_center(b_name))
        {
            out.push(
                MapRoute::new(
                    format!("cmp-{a_name}-{b_name}"),
                    GeoLocation::new(a_name, a.lon, a.lat),
                    GeoLocation::new(b_name, b.lon, b.lat),
                )
                .with_mode(RouteMode::Air)
                .with_label(format!("{a_name} ↔ {b_name}"))
                .with_color("#38bdf8")
                .with_weight(420.0),
            );
        }
    }
    out
}

/// Builds pinned callouts for the currently compared country names.
pub fn compare_callouts(names: &[String], arr: &HashMap<String, f64>) -> Vec<PinnedCountryCallout> {
    let colors = ["#38bdf8", "#818cf8", "#14b8a6", "#f59e0b"];
    names
        .iter()
        .enumerate()
        .filter_map(|(idx, name)| {
            let loc = country_center(name)?;
            let code = country_meta(name).map_or("--", |m| m.iso2);
            let metric = arr.get(name).map_or_else(
                || "Tracked market".to_owned(),
                |v| format!("${} ARR", format_compact_number(v * 1000.0)),
            );
            Some(PinnedCountryCallout {
                name: name.clone(),
                code: code.to_owned(),
                lon: loc.lon,
                lat: loc.lat,
                primary_metric: metric,
                secondary_metric: None,
                color: colors.get(idx % colors.len()).map(|c| (*c).to_owned()),
            })
        })
        .collect()
}

/// Search autocomplete + preset comparison bar mounted inside `world_map::Root`.
#[component]
pub fn SearchCompareBar(mut compared: Signal<Vec<String>>) -> Element {
    let mut query = use_signal(String::new);
    let mut wm = use_world_map();
    let q = query.read().trim().to_ascii_lowercase();

    let matches: Vec<String> = if q.is_empty() {
        Vec::new()
    } else {
        country_names()
            .into_iter()
            .filter(|name| {
                let lower = name.to_ascii_lowercase();
                if lower.contains(&q) {
                    return true;
                }
                if let Some(meta) = country_meta(name) {
                    return meta.iso2.to_ascii_lowercase().contains(&q)
                        || meta.iso3.to_ascii_lowercase().contains(&q)
                        || meta.capital.to_ascii_lowercase().contains(&q);
                }
                false
            })
            .take(5)
            .map(str::to_owned)
            .collect()
    };

    rsx! {
        div {
            style: "display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; margin-bottom: 0.625rem;",
            input {
                r#type: "search",
                "aria-label": "Search 177 countries",
                placeholder: "Search country, ISO, or capital…",
                value: "{query.read()}",
                style: "min-height: 2rem; padding: 0.25rem 0.625rem; border: 1px solid var(--kit-border-strong); border-radius: 6px; background: var(--kit-surface); color: var(--kit-fg); font-size: 0.8125rem; min-width: 14rem;",
                oninput: move |e| query.set(e.value()),
                onkeydown: {
                    let first = matches.first().cloned();
                    move |e: KeyboardEvent| {
                        if e.key() == Key::Named(NamedKey::Enter)
                            && let Some(target) = first.clone()
                        {
                            focus_and_pin(&mut wm, &mut compared, &target);
                            query.set(String::new());
                        }
                    }
                },
            }
            for (label, trio) in COMPARE_PRESETS {
                button {
                    key: "{label}",
                    r#type: "button",
                    class: "ak-wm-pill",
                    onclick: move |_| {
                        let list: Vec<String> = trio.iter().map(|s| (*s).to_owned()).collect();
                        let coords: Vec<GeoLocation> =
                            list.iter().filter_map(|n| country_center(n)).collect();
                        if !coords.is_empty() {
                            let min_lon = coords.iter().map(|c| c.lon).fold(f64::INFINITY, f64::min);
                            let max_lon = coords.iter().map(|c| c.lon).fold(f64::NEG_INFINITY, f64::max);
                            let min_lat = coords.iter().map(|c| c.lat).fold(f64::INFINITY, f64::min);
                            let max_lat = coords.iter().map(|c| c.lat).fold(f64::NEG_INFINITY, f64::max);
                            wm.fit_bounds(min_lon - 12.0, max_lon + 12.0, min_lat - 10.0, max_lat + 10.0);
                        }
                        compared.set(list);
                    },
                    "{label}"
                }
            }
            button {
                r#type: "button",
                class: "ak-wm-pill",
                onclick: move |_| compared.set(Vec::new()),
                "Clear Pins"
            }
        }
        if !matches.is_empty() {
            div { class: "ak-wm-pill-row", role: "listbox", "aria-label": "Country search suggestions",
                for item in matches.clone() {
                    {
                        let target = item.clone();
                        rsx! {
                            button {
                                key: "{item}",
                                r#type: "button",
                                class: "ak-wm-pill",
                                onclick: move |_| {
                                    focus_and_pin(&mut wm, &mut compared, &target);
                                    query.set(String::new());
                                },
                                "{item}"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn focus_and_pin(wm: &mut WorldMapContext, compared: &mut Signal<Vec<String>>, target: &str) {
    if let Some(loc) = country_center(target) {
        wm.fly_to(MapCamera { lon: loc.lon, lat: loc.lat, zoom: 2.2 });
    }
    wm.selected_country.set(Some(target.to_owned()));
    compared.with_mut(|list| {
        if !list.iter().any(|x| x == target) {
            if list.len() >= 3 {
                list.remove(0);
            }
            list.push(target.to_owned());
        }
    });
}

/// Side-by-side comparison table with live geodesic distance and initial bearing.
#[component]
pub fn CompareTable(names: Vec<String>, arr: HashMap<String, f64>) -> Element {
    if names.is_empty() {
        return rsx! {};
    }
    let leg = if let (Some(first), Some(second)) = (names.first(), names.get(1)) {
        country_center(first).zip(country_center(second)).map(|(a, b)| {
            let km = distance_km(a.lon, a.lat, b.lon, b.lat);
            let brg = initial_bearing_deg(a.lon, a.lat, b.lon, b.lat);
            let dir = compass_direction(brg);
            format!("{first} → {second}: {km:.0} km · {brg:.0}° {dir}")
        })
    } else {
        None
    };

    rsx! {
        div { style: "margin-top: 0.75rem; overflow-x: auto;",
            if let Some(leg_text) = leg {
                p { style: "margin: 0 0 0.375rem; font-size: 0.75rem; color: var(--kit-fg-secondary);", "Geodesic leg: {leg_text}" }
            }
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "Country" }
                        th { "ISO" }
                        th { "Capital" }
                        th { "Continent" }
                        th { "SaaS ARR" }
                    }
                }
                tbody {
                    for name in &names {
                        {
                            let meta = country_meta(name);
                            let iso = meta.map_or("—", |m| m.iso2);
                            let capital = meta.map_or("—", |m| m.capital);
                            let cont = meta.map_or("—", |m| m.continent.as_str());
                            let val = arr.get(name).map_or_else(
                                || "—".to_owned(),
                                |v| format!("${}", format_compact_number(v * 1000.0)),
                            );
                            rsx! {
                                tr { key: "{name}",
                                    td { "{name}" }
                                    td { "{iso}" }
                                    td { "{capital}" }
                                    td { "{cont}" }
                                    td { "{val}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
