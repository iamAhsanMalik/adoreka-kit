//! Datasets and builders for all 5 interactive `WorldMap` documentation scenarios.

use std::collections::HashMap;

use adoreka_kit::prelude::*;

/// Skewed `SaaS` ARR dataset keyed by canonical Natural Earth country name.
pub fn skewed_saas_arr() -> HashMap<String, f64> {
    HashMap::from([
        ("United States of America".to_string(), 52_400.0),
        ("China".to_string(), 14_200.0),
        ("Germany".to_string(), 8_400.0),
        ("United Kingdom".to_string(), 7_100.0),
        ("Japan".to_string(), 4_900.0),
        ("Canada".to_string(), 4_100.0),
        ("France".to_string(), 3_600.0),
        ("Singapore".to_string(), 2_850.0),
        ("India".to_string(), 2_100.0),
        ("Australia".to_string(), 1_950.0),
        ("Malaysia".to_string(), 1_450.0),
        ("United Arab Emirates".to_string(), 1_250.0),
        ("Brazil".to_string(), 980.0),
        ("Indonesia".to_string(), 680.0),
        ("Pakistan".to_string(), 420.0),
        ("South Africa".to_string(), 340.0),
        ("Mexico".to_string(), 290.0),
    ])
}

/// Curated macro metadata rows displayed inside `world_map::CountryCard`.
pub fn demo_custom_metadata() -> HashMap<String, Vec<(String, String)>> {
    let arr = skewed_saas_arr();
    let facts = [
        ("United States of America", "334.9M", "$27.7T"),
        ("China", "1.41B", "$17.8T"),
        ("Germany", "84.5M", "$4.53T"),
        ("United Kingdom", "68.4M", "$3.38T"),
        ("Japan", "124.5M", "$4.21T"),
        ("Canada", "40.1M", "$2.14T"),
        ("France", "68.2M", "$3.05T"),
        ("Singapore", "5.92M", "$501B"),
        ("India", "1.43B", "$3.57T"),
        ("Australia", "26.6M", "$1.72T"),
        ("Malaysia", "34.3M", "$400B"),
        ("United Arab Emirates", "9.52M", "$504B"),
        ("Brazil", "216.4M", "$2.17T"),
        ("Indonesia", "277.5M", "$1.37T"),
        ("Pakistan", "240.5M", "$338B"),
        ("South Africa", "60.4M", "$378B"),
        ("Mexico", "128.5M", "$1.79T"),
    ];

    let mut out = HashMap::new();
    for (name, pop, gdp) in facts {
        let mut rows = vec![
            ("Population".to_string(), pop.to_string()),
            ("GDP (est.)".to_string(), gdp.to_string()),
        ];
        if let Some(&v) = arr.get(name) {
            rows.push(("SaaS ARR".to_string(), format!("${}", format_compact_number(v * 1000.0))));
        }
        out.insert(name.to_string(), rows);
    }
    out
}

/// Default pinned callout countries for the Search & Compare scenario.
#[allow(dead_code)]
pub fn default_pinned_callouts() -> Vec<PinnedCountryCallout> {
    vec![
        PinnedCountryCallout {
            name: "United States".into(),
            code: "US".into(),
            lon: -95.7129,
            lat: 37.0902,
            primary_metric: "$1.24M · 38.6k orders".into(),
            secondary_metric: Some("+11.7% MoM".to_string()),
            color: Some("#38bdf8".to_string()),
        },
        PinnedCountryCallout {
            name: "Germany".into(),
            code: "DE".into(),
            lon: 10.4515,
            lat: 51.1657,
            primary_metric: "$466k · 14.8k orders".into(),
            secondary_metric: Some("+12.4% MoM".to_string()),
            color: Some("#f97316".to_string()),
        },
        PinnedCountryCallout {
            name: "Singapore".into(),
            code: "SG".into(),
            lon: 103.8198,
            lat: 1.3521,
            primary_metric: "$390k · 11.1k orders".into(),
            secondary_metric: Some("+21.0% MoM".to_string()),
            color: Some("#14b8a6".to_string()),
        },
        PinnedCountryCallout {
            name: "Malaysia".into(),
            code: "MY".into(),
            lon: 101.9758,
            lat: 4.2105,
            primary_metric: "$482k · 14.2k orders".into(),
            secondary_metric: Some("+18.4% MoM".to_string()),
            color: Some("#818cf8".to_string()),
        },
    ]
}

/// Proportional global edge `PoP` markers with health status indicators.
pub fn edge_status_markers(filter: Option<MarkerStatus>) -> Vec<MapMarker> {
    let all = vec![
        MapMarker::new("us-east", "Virginia Core (iad1)", -77.49, 39.04)
            .with_value(28_400.0)
            .with_status(MarkerStatus::Healthy)
            .with_pulse(true),
        MapMarker::new("eu-central", "Frankfurt Core (fra1)", 8.68, 50.11)
            .with_value(19_200.0)
            .with_status(MarkerStatus::Healthy),
        MapMarker::new("ap-se", "Singapore Edge (sin1)", 103.82, 1.35)
            .with_value(14_800.0)
            .with_status(MarkerStatus::Healthy)
            .with_pulse(true),
        MapMarker::new("my-kl", "Kuala Lumpur PoP (kul1)", 101.6869, 3.1390)
            .with_value(8_600.0)
            .with_status(MarkerStatus::Healthy),
        MapMarker::new("ap-ne", "Tokyo Edge (hnd1)", 139.69, 35.69)
            .with_value(16_100.0)
            .with_status(MarkerStatus::Degraded)
            .with_pulse(true),
        MapMarker::new("eu-west", "London Edge (lhr1)", -0.12, 51.51)
            .with_value(12_300.0)
            .with_status(MarkerStatus::Healthy),
        MapMarker::new("sa-east", "São Paulo PoP (gru1)", -46.63, -23.55)
            .with_value(4_900.0)
            .with_status(MarkerStatus::Outage)
            .with_pulse(true),
        MapMarker::new("ap-south", "Mumbai PoP (bom1)", 72.88, 19.08)
            .with_value(11_400.0)
            .with_status(MarkerStatus::Degraded),
        MapMarker::new("oc-syd", "Sydney PoP (syd1)", 151.21, -33.87)
            .with_value(6_200.0)
            .with_status(MarkerStatus::Healthy),
    ];

    all.into_iter().filter(|m| filter.is_none() || m.status == filter).collect()
}

/// Weighted great-circle SLERP routes across maritime, air, and express corridors.
pub fn supply_chain_routes(mode_filter: Option<RouteMode>, animated: bool) -> Vec<MapRoute> {
    let all = vec![
        MapRoute::new(
            "sin-rtm",
            GeoLocation::new("Port of Singapore", 103.82, 1.26),
            GeoLocation::new("Port of Rotterdam", 4.48, 51.92),
        )
        .with_mode(RouteMode::Sea)
        .with_label("Singapore → Rotterdam")
        .with_color("#38bdf8")
        .with_weight(920.0)
        .with_animated(animated),
        MapRoute::new(
            "hnd-lax",
            GeoLocation::new("Tokyo Haneda", 139.78, 35.55),
            GeoLocation::new("Los Angeles LAX", -118.41, 33.94),
        )
        .with_mode(RouteMode::Air)
        .with_label("Tokyo → Los Angeles")
        .with_color("#818cf8")
        .with_weight(640.0)
        .with_animated(animated),
        MapRoute::new(
            "kul-dxb",
            GeoLocation::new("Kuala Lumpur KUL", 101.71, 2.75),
            GeoLocation::new("Dubai DXB", 55.36, 25.25),
        )
        .with_mode(RouteMode::Express)
        .with_label("Kuala Lumpur → Dubai")
        .with_color("#22c55e")
        .with_weight(420.0)
        .with_animated(animated),
        MapRoute::new(
            "jfk-lhr",
            GeoLocation::new("New York JFK", -73.78, 40.64),
            GeoLocation::new("London LHR", -0.45, 51.47),
        )
        .with_mode(RouteMode::Air)
        .with_label("New York → London")
        .with_color("#f59e0b")
        .with_weight(780.0)
        .with_animated(animated),
        MapRoute::new(
            "khi-syd",
            GeoLocation::new("Karachi Port", 66.98, 24.84),
            GeoLocation::new("Sydney Port", 151.21, -33.86),
        )
        .with_mode(RouteMode::Sea)
        .with_label("Karachi → Sydney")
        .with_color("#ec4899")
        .with_weight(240.0)
        .with_animated(animated),
    ];

    all.into_iter().filter(|r| mode_filter.is_none() || Some(r.mode) == mode_filter).collect()
}
