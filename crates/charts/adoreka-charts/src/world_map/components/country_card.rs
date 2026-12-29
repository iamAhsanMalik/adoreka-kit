//! Headless composable `world_map::CountryCard` inspector component.

use adoreka_charts_core::format_number;
use adoreka_charts_core::world_map::CountryInfo;
use dioxus::prelude::*;

use super::super::context::{InspectorPlacement, use_world_map};

/// Headless composable Country Inspector card.
#[component]
pub fn CountryCard(
    #[props(default)] placement: InspectorPlacement,
    #[props(default = true)] show_flag: bool,
    #[props(default = true)] show_iso: bool,
    #[props(default = true)] show_capital: bool,
    #[props(default = true)] show_region: bool,
    #[props(default = true)] show_currency: bool,
    #[props(default = true)] show_dial_code: bool,
    #[props(default = true)] show_timezone: bool,
    #[props(default = true)] show_area: bool,
    #[props(default = true)] show_coordinates: bool,
    #[props(default = true)] show_metric: bool,
    #[props(default = true)] show_custom_fields: bool,
    #[props(default)] class: String,
    #[props(default)] children: Option<Element>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut ctx = use_world_map();
    let selected = ctx.selected_info();
    let ocean_click = ctx.last_map_click.read().clone().filter(|c| c.country.is_none());

    if selected.is_none() && ocean_click.is_none() {
        return rsx! {};
    }

    let pos_style = match placement {
        InspectorPlacement::TopRight => {
            "position:absolute;top:12px;right:12px;bottom:auto;left:auto;z-index:20;"
        }
        InspectorPlacement::BottomLeft => {
            "position:absolute;top:auto;right:auto;bottom:12px;left:12px;z-index:20;"
        }
        InspectorPlacement::Inline | InspectorPlacement::Unstyled => "",
    };

    if let Some(custom_children) = children {
        return rsx! {
            aside {
                "data-world-map-card": "",
                "data-placement": placement.as_str(),
                style: "{pos_style}",
                class: "{class}",
                ..attributes,
                {custom_children}
            }
        };
    }

    rsx! {
        aside {
            "data-world-map-card": "",
            "data-placement": placement.as_str(),
            role: "region",
            "aria-label": "Selected location details",
            style: "{pos_style}",
            class: "{class}",
            ..attributes,
            if let Some(info) = selected {
                CountryDetails {
                    info,
                    show_flag,
                    show_iso,
                    show_capital,
                    show_region,
                    show_currency,
                    show_dial_code,
                    show_timezone,
                    show_area,
                    show_coordinates,
                    show_metric,
                    show_custom_fields,
                    on_close: move |()| ctx.clear_selection(),
                }
            } else if let Some(click) = ocean_click {
                div { "data-card-header": "",
                    strong { "data-card-name": "", "Open Water" }
                    button {
                        r#type: "button",
                        "data-card-close": "",
                        "aria-label": "Close location details",
                        onclick: move |_| ctx.clear_selection(),
                        "×"
                    }
                }
                dl { "data-card-facts": "",
                    div { "data-card-row": "",
                        dt { "Coordinates" }
                        dd { "{click.lat:.2}°, {click.lon:.2}°" }
                    }
                    if let Some((near_name, near_km)) = click.nearest_country {
                        div { "data-card-row": "",
                            dt { "Nearest" }
                            dd { "{near_name} ({format_number(near_km)} km)" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CountryDetails(
    info: CountryInfo,
    show_flag: bool,
    show_iso: bool,
    show_capital: bool,
    show_region: bool,
    show_currency: bool,
    show_dial_code: bool,
    show_timezone: bool,
    show_area: bool,
    show_coordinates: bool,
    show_metric: bool,
    show_custom_fields: bool,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        div { "data-card-header": "",
            div { "data-card-title-group": "",
                if show_flag {
                    span { "data-card-flag": "", "data-iso2": "{info.iso2}", "aria-hidden": "true", "{info.flag}" }
                }
                div {
                    strong { "data-card-name": "", "{info.name}" }
                    if show_iso && info.iso2 != "—" {
                        span { "data-card-iso": "", "{info.iso2} · {info.iso3}" }
                    }
                }
            }
            button {
                r#type: "button",
                "data-card-close": "",
                "aria-label": "Close country details",
                onclick: move |_| on_close.call(()),
                "×"
            }
        }
        dl { "data-card-facts": "",
            if show_capital {
                div { "data-card-row": "", dt { "Capital" } dd { "{info.capital}" } }
            }
            if show_region {
                div { "data-card-row": "", dt { "Region" } dd { "{info.continent.as_str()} · {info.subregion}" } }
            }
            if show_currency {
                div { "data-card-row": "", dt { "Currency" } dd { "{info.currency_code} ({info.currency_symbol})" } }
            }
            if show_dial_code {
                div { "data-card-row": "", dt { "Dial Code" } dd { "{info.dial_code}" } }
            }
            if show_timezone {
                div { "data-card-row": "", dt { "Timezone" } dd { "{info.utc_offset}" } }
            }
            if let Some(area) = info.area_km2.filter(|_| show_area) {
                div { "data-card-row": "", dt { "Area" } dd { "{format_number(area as f64)} km²" } }
            }
            if show_coordinates {
                div { "data-card-row": "", dt { "Coords" } dd { "{info.centroid_lat:.2}°, {info.centroid_lon:.2}°" } }
            }
            if let Some(val) = info.metric_value.filter(|_| show_metric) {
                div { "data-card-row": "", dt { "Metric" } dd { "{format_number(val)}" } }
            }
            if show_custom_fields {
                for (k, v) in &info.custom_fields {
                    div { key: "cf-{k}", "data-card-row": "", dt { "{k}" } dd { "{v}" } }
                }
            }
        }
    }
}
