//! O(1) lazy alias normalization, metadata/geometry lookup indices, port presets,
//! and [`CountryInfo`] resolution.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::world_map::COUNTRIES;
use crate::world_map::geodesy::GeoLocation;
use crate::world_map::meta_table::COUNTRY_META_TABLE;

use super::{CountryInfo, CountryMeta, infer_continent, iso2_to_flag};

/// Known Natural Earth `ADMIN` / `NAME` and common-name alias pairs `(alias, canonical)`.
static COUNTRY_ALIASES: &[(&str, &str)] = &[
    ("United Republic of Tanzania", "Tanzania"),
    ("Democratic Republic of the Congo", "Dem. Rep. Congo"),
    ("Republic of the Congo", "Congo"),
    ("Republic of Serbia", "Serbia"),
    ("Czech Republic", "Czechia"),
    ("eSwatini", "Eswatini"),
    ("Swaziland", "Eswatini"),
    ("Macedonia", "North Macedonia"),
    ("The Bahamas", "Bahamas"),
    ("Falkland Is.", "Falkland Islands"),
    ("Falkland Islands / Malvinas", "Falkland Islands"),
    ("W. Sahara", "Western Sahara"),
    ("Fr. S. Antarctic Lands", "French Southern and Antarctic Lands"),
    ("Bosnia and Herz.", "Bosnia and Herzegovina"),
    ("Central African Rep.", "Central African Republic"),
    ("Dominican Rep.", "Dominican Republic"),
    ("Eq. Guinea", "Equatorial Guinea"),
    ("Solomon Is.", "Solomon Islands"),
    ("S. Sudan", "South Sudan"),
    ("N. Cyprus", "Northern Cyprus"),
    ("East Timor", "Timor-Leste"),
    ("Ivory Coast", "Côte d'Ivoire"),
    ("Dem. Rep. Korea", "North Korea"),
    ("Korea", "South Korea"),
    ("Republic of Korea", "South Korea"),
    ("Lao PDR", "Laos"),
    ("Brunei Darussalam", "Brunei"),
    ("Viet Nam", "Vietnam"),
    ("Russian Federation", "Russia"),
    ("Syrian Arab Republic", "Syria"),
    ("Islamic Republic of Iran", "Iran"),
    ("United States", "United States of America"),
    ("Guinea Bissau", "Guinea-Bissau"),
    ("The Gambia", "Gambia"),
    ("Republic of Moldova", "Moldova"),
    ("Slovak Republic", "Slovakia"),
    ("Palestine", "Palestine"),
    ("West Bank", "Palestine"),
];

/// Non-sovereign / disputed ISO3 entries whose ISO2 code collides with a sovereign country
/// in `COUNTRY_META_TABLE` (`"CY"` -> Cyprus `CYP`, `"SO"` -> Somalia `SOM`).
const CONTESTED_ISO2_SECONDARY_ISO3: &[&str] = &["CYN", "SOL"];

/// Approximate `(lon, lat)` centroid for metadata-only countries absent from the
/// 1:110m Natural Earth polygon dataset (`data.rs`).
fn meta_only_center(iso3: &str) -> Option<(f64, f64)> {
    match iso3 {
        "SGP" => Some((103.8198, 1.3521)),
        _ => None,
    }
}

/// Inserts deterministic ISO2 (excluding contested duplicates) and ISO3 aliases into `map`.
fn insert_iso_codes(map: &mut HashMap<String, usize>, iso2: &str, iso3: &str, value: usize) {
    if iso2.len() == 2 && iso2.is_ascii() && !CONTESTED_ISO2_SECONDARY_ISO3.contains(&iso3) {
        map.entry(iso2.to_ascii_lowercase()).or_insert(value);
        if iso2.eq_ignore_ascii_case("GB") {
            map.entry("uk".to_owned()).or_insert(value);
        }
    }
    if iso3.len() == 3 && iso3.is_ascii() {
        map.entry(iso3.to_ascii_lowercase()).or_insert(value);
    }
}

/// Lazy O(1) index mapping lowercased canonical names, alias keys, ISO2 (deterministic),
/// and ISO3 codes to `COUNTRY_META_TABLE`.
fn meta_index() -> &'static HashMap<String, usize> {
    static META_INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
    META_INDEX.get_or_init(|| {
        let mut map = HashMap::with_capacity(COUNTRY_META_TABLE.len() * 3 + COUNTRY_ALIASES.len());
        for (idx, meta) in COUNTRY_META_TABLE.iter().enumerate() {
            map.insert(meta.name.to_lowercase(), idx);
        }
        for &(alias, canonical) in COUNTRY_ALIASES {
            if let Some(&idx) = map.get(&canonical.to_lowercase()) {
                map.insert(alias.to_lowercase(), idx);
            }
        }
        // Iterate `COUNTRY_META_TABLE` in fixed order so contested ISO2 codes are deterministic.
        for (idx, meta) in COUNTRY_META_TABLE.iter().enumerate() {
            insert_iso_codes(&mut map, meta.iso2, meta.iso3, idx);
        }
        map
    })
}

/// Lazy O(1) index mapping lowercased Natural Earth names, canonical names, aliases,
/// deterministic ISO2 codes, and ISO3 codes to indices inside [`COUNTRIES`].
/// Exact dataset names always take precedence.
fn geom_index() -> &'static HashMap<String, usize> {
    static GEOM_INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
    GEOM_INDEX.get_or_init(|| {
        let m_index = meta_index();
        let mut map = HashMap::with_capacity(COUNTRIES.len() * 3 + COUNTRY_ALIASES.len());
        let mut meta_to_geom: HashMap<usize, usize> = HashMap::with_capacity(COUNTRIES.len());

        // Pass 1: exact Natural Earth names always win.
        for (idx, c) in COUNTRIES.iter().enumerate() {
            let lower = c.name.to_lowercase();
            map.insert(lower.clone(), idx);
            if let Some(&m_idx) = m_index.get(&lower) {
                meta_to_geom.entry(m_idx).or_insert(idx);
            }
        }
        // Pass 2: canonical metadata names in deterministic table order.
        for (m_idx, meta) in COUNTRY_META_TABLE.iter().enumerate() {
            if let Some(&g_idx) = meta_to_geom.get(&m_idx) {
                map.entry(meta.name.to_lowercase()).or_insert(g_idx);
            }
        }
        // Pass 3: aliases.
        for &(alias, canonical) in COUNTRY_ALIASES {
            if let Some(&m_idx) = m_index.get(&canonical.to_lowercase())
                && let Some(&g_idx) = meta_to_geom.get(&m_idx)
            {
                map.entry(alias.to_lowercase()).or_insert(g_idx);
            }
        }
        // Pass 4: ISO2/ISO3 codes (plus "uk" for "GB") in deterministic `COUNTRY_META_TABLE` order.
        for (m_idx, meta) in COUNTRY_META_TABLE.iter().enumerate() {
            if let Some(&g_idx) = meta_to_geom.get(&m_idx) {
                insert_iso_codes(&mut map, meta.iso2, meta.iso3, g_idx);
            }
        }
        map
    })
}

/// Lazy O(1) table mapping each `COUNTRIES` index directly to its `COUNTRY_META_TABLE` index.
fn geom_meta_table() -> &'static [Option<usize>] {
    static GEOM_META: OnceLock<Vec<Option<usize>>> = OnceLock::new();
    GEOM_META.get_or_init(|| {
        let m_index = meta_index();
        COUNTRIES.iter().map(|c| m_index.get(&c.name.to_lowercase()).copied()).collect()
    })
}

/// Normalizes known Natural Earth `ADMIN` / `NAME` spelling variants to canonical keys in `COUNTRY_META_TABLE`.
#[cfg(test)]
pub(super) fn canonical_country_name(name: &str) -> &str {
    match meta_index().get(&name.to_lowercase()) {
        Some(&idx) => COUNTRY_META_TABLE[idx].name,
        None => name,
    }
}

/// Runs `f` with an ASCII-lowercased copy of `name`, using a stack buffer for typical country
/// names (<= 64 bytes) and falling back to heap allocation only for long/non-ASCII input.
#[inline]
fn with_lower<R>(name: &str, f: impl FnOnce(&str) -> R) -> R {
    if name.is_ascii() && name.len() <= 64 {
        let mut buf = [0u8; 64];
        for (dst, src) in buf.iter_mut().zip(name.bytes()) {
            *dst = src.to_ascii_lowercase();
        }
        let lower = std::str::from_utf8(&buf[..name.len()]).unwrap_or(name);
        f(lower)
    } else {
        let lower = name.to_lowercase();
        f(&lower)
    }
}

/// Looks up curated static metadata for any Natural Earth country name in O(1) time
/// (case-insensitive, with automatic `ADMIN`/`NAME` alias normalization).
#[must_use]
pub fn country_meta(name: &str) -> Option<&'static CountryMeta> {
    with_lower(name, |lower| meta_index().get(lower).map(|&idx| &COUNTRY_META_TABLE[idx]))
}

/// O(1) lookup of a [`COUNTRIES`] geometry index by name, canonical name, or alias
/// (case-insensitive).
#[must_use]
pub fn country_geom_index(name: &str) -> Option<usize> {
    with_lower(name, |lower| geom_index().get(lower).copied())
}

/// O(1) zero-allocation lookup of [`CountryMeta`] by [`COUNTRIES`] slice index.
#[inline]
pub(crate) fn country_meta_by_geom_index(index: usize) -> Option<&'static CountryMeta> {
    geom_meta_table().get(index).and_then(|opt| opt.map(|m_idx| &COUNTRY_META_TABLE[m_idx]))
}

/// Returns the approximate centroid [`GeoLocation`] of a country by name, alias, ISO2,
/// or ISO3 code (case-insensitive, O(1) lookup). Falls back to built-in coordinates for
/// metadata-only microstates such as Singapore (`"SG"` / `"SGP"`).
pub fn country_center(name: &str) -> Option<GeoLocation> {
    if let Some(idx) = country_geom_index(name) {
        let c = &COUNTRIES[idx];
        return Some(GeoLocation::new(c.name, c.centroid_lon, c.centroid_lat));
    }
    let meta = country_meta(name)?;
    let (lon, lat) = meta_only_center(meta.iso3)?;
    Some(GeoLocation::new(meta.name, lon, lat))
}

/// Returns all 177 bundled Natural Earth country names in dataset order.
pub fn country_names() -> Vec<&'static str> {
    COUNTRIES.iter().map(|c| c.name).collect()
}

/// Built-in major international logistics and maritime/air hub presets.
pub fn port_presets() -> Vec<GeoLocation> {
    vec![
        GeoLocation::new("Port Klang (MY)", 101.3928, 3.0005),
        GeoLocation::new("Singapore (SG)", 103.8198, 1.2644),
        GeoLocation::new("Rotterdam (NL)", 4.4777, 51.9244),
        GeoLocation::new("Shanghai (CN)", 121.4737, 31.2304),
        GeoLocation::new("Los Angeles (US)", -118.2437, 33.7405),
        GeoLocation::new("Dubai Jebel Ali (AE)", 55.0273, 24.9857),
        GeoLocation::new("Karachi (PK)", 67.0011, 24.8607),
        GeoLocation::new("Mumbai Nhava Sheva (IN)", 72.9492, 18.9499),
        GeoLocation::new("London (GB)", -0.1276, 51.5072),
        GeoLocation::new("Tokyo (JP)", 139.6917, 35.6895),
    ]
}

/// Resolves complete static + extensible [`CountryInfo`] for any of the 177 Natural Earth
/// countries or metadata-only microstates (such as Singapore), accepting names, aliases, ISO2,
/// or ISO3 codes (case-insensitive).
#[must_use]
pub fn resolve_country_info(
    name: &str,
    metric_value: Option<f64>,
    custom_fields: Vec<(String, String)>,
) -> Option<CountryInfo> {
    if let Some(idx) = country_geom_index(name) {
        let geom = &COUNTRIES[idx];
        return Some(if let Some(m) = country_meta_by_geom_index(idx) {
            country_info_from_meta(
                geom.name,
                m,
                geom.centroid_lon,
                geom.centroid_lat,
                metric_value,
                custom_fields,
            )
        } else {
            let continent = infer_continent(geom.centroid_lon, geom.centroid_lat);
            CountryInfo {
                name: geom.name.to_string(),
                iso2: "—".to_string(),
                iso3: "—".to_string(),
                flag: "🌐".to_string(),
                capital: "—".to_string(),
                continent,
                subregion: continent.as_str().to_string(),
                currency_code: "—".to_string(),
                currency_symbol: "—".to_string(),
                dial_code: "—".to_string(),
                utc_offset: format!("UTC{:+03}:00", (geom.centroid_lon / 15.0).round() as i32),
                area_km2: None,
                centroid_lon: geom.centroid_lon,
                centroid_lat: geom.centroid_lat,
                metric_value,
                custom_fields,
            }
        });
    }
    let meta = country_meta(name)?;
    let (lon, lat) = meta_only_center(meta.iso3)?;
    Some(country_info_from_meta(meta.name, meta, lon, lat, metric_value, custom_fields))
}

fn country_info_from_meta(
    name: &str,
    m: &CountryMeta,
    centroid_lon: f64,
    centroid_lat: f64,
    metric_value: Option<f64>,
    custom_fields: Vec<(String, String)>,
) -> CountryInfo {
    CountryInfo {
        name: name.to_string(),
        iso2: m.iso2.to_string(),
        iso3: m.iso3.to_string(),
        flag: iso2_to_flag(m.iso2),
        capital: m.capital.to_string(),
        continent: m.continent,
        subregion: m.subregion.to_string(),
        currency_code: m.currency_code.to_string(),
        currency_symbol: m.currency_symbol.to_string(),
        dial_code: m.dial_code.to_string(),
        utc_offset: m.utc_offset.to_string(),
        area_km2: Some(m.area_km2),
        centroid_lon,
        centroid_lat,
        metric_value,
        custom_fields,
    }
}
