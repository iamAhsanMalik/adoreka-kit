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

/// Lazy O(1) index mapping lowercased canonical names and alias keys to `COUNTRY_META_TABLE`.
fn meta_index() -> &'static HashMap<String, usize> {
    static META_INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
    META_INDEX.get_or_init(|| {
        let mut map = HashMap::with_capacity(COUNTRY_META_TABLE.len() + COUNTRY_ALIASES.len());
        for (idx, meta) in COUNTRY_META_TABLE.iter().enumerate() {
            map.insert(meta.name.to_lowercase(), idx);
        }
        for &(alias, canonical) in COUNTRY_ALIASES {
            if let Some(&idx) = map.get(&canonical.to_lowercase()) {
                map.insert(alias.to_lowercase(), idx);
            }
        }
        map
    })
}

/// Lazy O(1) index mapping lowercased Natural Earth names, canonical names, and aliases to
/// indices inside [`COUNTRIES`]. Exact dataset names always take precedence.
fn geom_index() -> &'static HashMap<String, usize> {
    static GEOM_INDEX: OnceLock<HashMap<String, usize>> = OnceLock::new();
    GEOM_INDEX.get_or_init(|| {
        let m_index = meta_index();
        let mut map = HashMap::with_capacity(COUNTRIES.len() + COUNTRY_ALIASES.len());
        let mut meta_to_geom: HashMap<usize, usize> = HashMap::with_capacity(COUNTRIES.len());

        // Pass 1: exact Natural Earth names always win.
        for (idx, c) in COUNTRIES.iter().enumerate() {
            let lower = c.name.to_lowercase();
            map.insert(lower.clone(), idx);
            if let Some(&m_idx) = m_index.get(&lower) {
                meta_to_geom.entry(m_idx).or_insert(idx);
            }
        }
        // Pass 2: canonical metadata names.
        for (&m_idx, &g_idx) in &meta_to_geom {
            let canon_key = COUNTRY_META_TABLE[m_idx].name.to_lowercase();
            map.entry(canon_key).or_insert(g_idx);
        }
        // Pass 3: aliases.
        for &(alias, canonical) in COUNTRY_ALIASES {
            if let Some(&m_idx) = m_index.get(&canonical.to_lowercase())
                && let Some(&g_idx) = meta_to_geom.get(&m_idx)
            {
                map.entry(alias.to_lowercase()).or_insert(g_idx);
            }
        }
        // Pass 4: ISO2 codes (plus common "UK" alias for "GB") without overriding names/aliases.
        for (&m_idx, &g_idx) in &meta_to_geom {
            let iso2 = COUNTRY_META_TABLE[m_idx].iso2;
            if iso2.len() == 2 && iso2.is_ascii() {
                map.entry(iso2.to_ascii_lowercase()).or_insert(g_idx);
                if iso2.eq_ignore_ascii_case("GB") {
                    map.entry("uk".to_owned()).or_insert(g_idx);
                }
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

/// Returns the approximate centroid [`GeoLocation`] of a bundled Natural Earth country by name
/// or alias (case-insensitive, O(1) lookup).
pub fn country_center(name: &str) -> Option<GeoLocation> {
    let idx = country_geom_index(name)?;
    let c = &COUNTRIES[idx];
    Some(GeoLocation::new(c.name, c.centroid_lon, c.centroid_lat))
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
/// countries (case-insensitive, with automatic alias resolution such as `"United States"`).
#[must_use]
pub fn resolve_country_info(
    name: &str,
    metric_value: Option<f64>,
    custom_fields: Vec<(String, String)>,
) -> Option<CountryInfo> {
    let idx = country_geom_index(name)?;
    let geom = &COUNTRIES[idx];
    if let Some(m) = country_meta_by_geom_index(idx) {
        Some(CountryInfo {
            name: geom.name.to_string(),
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
            centroid_lon: geom.centroid_lon,
            centroid_lat: geom.centroid_lat,
            metric_value,
            custom_fields,
        })
    } else {
        let continent = infer_continent(geom.centroid_lon, geom.centroid_lat);
        Some(CountryInfo {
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
        })
    }
}
