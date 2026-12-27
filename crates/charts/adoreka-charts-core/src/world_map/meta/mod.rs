//! Static geographic, political, and reference metadata for all 177 Natural Earth 1:110m
//! countries and territories, regional-indicator Unicode flags, and built-in map color themes.

mod lookup;

#[cfg(test)]
mod tests;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use crate::world_map::geodesy::nearest_country;
pub(crate) use lookup::country_meta_by_geom_index;
pub use lookup::{
    country_center, country_geom_index, country_meta, country_names, port_presets,
    resolve_country_info,
};

/// Major world continent classification used for regional theming and filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Continent {
    /// `Africa` variant.
    Africa,
    /// `Antarctica` variant.
    Antarctica,
    /// `Asia` variant.
    Asia,
    /// `Europe` variant.
    Europe,
    /// `NorthAmerica` variant.
    NorthAmerica,
    /// `Oceania` variant.
    Oceania,
    /// `SouthAmerica` variant.
    SouthAmerica,
}

impl Continent {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Africa => "Africa",
            Self::Antarctica => "Antarctica",
            Self::Asia => "Asia",
            Self::Europe => "Europe",
            Self::NorthAmerica => "North America",
            Self::Oceania => "Oceania",
            Self::SouthAmerica => "South America",
        }
    }

    /// Constant `fn`.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Africa => "africa",
            Self::Antarctica => "antarctica",
            Self::Asia => "asia",
            Self::Europe => "europe",
            Self::NorthAmerica => "north-america",
            Self::Oceania => "oceania",
            Self::SouthAmerica => "south-america",
        }
    }
}

/// Built-in color and headless map styling themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MapTheme {
    /// Dark ocean navy with muted dark-mode continent colors and globe atmosphere.
    #[default]
    AppleDark,
    /// Light ocean blue with daytime pastel continent colors.
    AppleLight,
    /// High-contrast 8-color political atlas where neighboring countries stand out clearly.
    Political,
    /// Warm editorial cartographic parchment atlas.
    Atlas,
    /// Strictly neutral monochrome slate driven by `--dx-map-*` CSS custom properties.
    Monochrome,
}

impl MapTheme {
    /// Constant `fn`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AppleDark => "apple-dark",
            Self::AppleLight => "apple-light",
            Self::Political => "political",
            Self::Atlas => "atlas",
            Self::Monochrome => "monochrome",
        }
    }

    /// Constant `fn`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AppleDark => "Apple Dark",
            Self::AppleLight => "Apple Light",
            Self::Political => "Political",
            Self::Atlas => "Atlas",
            Self::Monochrome => "Monochrome",
        }
    }

    /// Constant `fn`.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::AppleDark => Self::AppleLight,
            Self::AppleLight => Self::Political,
            Self::Political => Self::Atlas,
            Self::Atlas => Self::Monochrome,
            Self::Monochrome => Self::AppleDark,
        }
    }

    /// Ocean gradient `(center_color, edge_color)` for 3D Globe & Flat water surface.
    pub const fn ocean_colors(self) -> (&'static str, &'static str) {
        match self {
            Self::AppleDark => ("#102a49", "#071324"),
            Self::AppleLight => ("#d4efff", "#9dd5f7"),
            Self::Political => ("#0d1b2a", "#07111d"),
            Self::Atlas => ("#dce8ec", "#b8cfd8"),
            Self::Monochrome => ("var(--dx-map-ocean, #0b1220)", "var(--dx-map-ocean, #0b1220)"),
        }
    }

    /// Border / coastline stroke color for unselected countries.
    pub const fn land_stroke(self) -> &'static str {
        match self {
            Self::AppleDark => "#2c4257",
            Self::AppleLight => "#94b5a6",
            Self::Political => "#0f172a",
            Self::Atlas => "#8d7b68",
            Self::Monochrome => "var(--dx-map-land-stroke, #475569)",
        }
    }

    /// Resolves a country's base land fill color under this theme.
    pub fn country_fill(self, continent: Continent, country_idx: usize) -> &'static str {
        match self {
            Self::AppleDark => match continent {
                Continent::NorthAmerica => "#26463d",
                Continent::SouthAmerica => "#284d3b",
                Continent::Europe => "#2d3f54",
                Continent::Africa => "#4a4332",
                Continent::Asia => "#2b4744",
                Continent::Oceania => "#4c3b36",
                Continent::Antarctica => "#334155",
            },
            Self::AppleLight => match continent {
                Continent::NorthAmerica => "#cde8c5",
                Continent::SouthAmerica => "#bfe3b4",
                Continent::Europe => "#d9e6c7",
                Continent::Africa => "#f0e5c2",
                Continent::Asia => "#d4e9c8",
                Continent::Oceania => "#eddcc2",
                Continent::Antarctica => "#eef4f8",
            },
            Self::Political => {
                const PALETTE: [&str; 8] = [
                    "#3b82f6", "#10b981", "#f59e0b", "#ec4899", "#8b5cf6", "#06b6d4", "#f97316",
                    "#84cc16",
                ];
                PALETTE[country_idx % PALETTE.len()]
            }
            Self::Atlas => match continent {
                Continent::NorthAmerica => "#e7d8b9",
                Continent::SouthAmerica => "#d8e2bd",
                Continent::Europe => "#e8cbb8",
                Continent::Africa => "#f0dfb6",
                Continent::Asia => "#dce3c5",
                Continent::Oceania => "#e5ccb8",
                Continent::Antarctica => "#f2f0ea",
            },
            Self::Monochrome => "var(--dx-map-land, #1e293b)",
        }
    }
}

/// Static geographic & political metadata that does not change daily.
///
/// Only derives `Serialize` (not `Deserialize`) under the `serde` feature because its fields
/// borrow static string slices from the bundled table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct CountryMeta {
    /// Configured `name` value (name).
    pub name: &'static str,
    /// Configured `iso2` value (iso2).
    pub iso2: &'static str,
    /// Configured `iso3` value (iso3).
    pub iso3: &'static str,
    /// Configured `capital` value (capital).
    pub capital: &'static str,
    /// Configured `continent` value (continent).
    pub continent: Continent,
    /// Configured `subregion` value (subregion).
    pub subregion: &'static str,
    /// Configured `currency_code` value (currency code).
    pub currency_code: &'static str,
    /// Configured `currency_symbol` value (currency symbol).
    pub currency_symbol: &'static str,
    /// Configured `dial_code` value (dial code).
    pub dial_code: &'static str,
    /// Configured `utc_offset` value (utc offset).
    pub utc_offset: &'static str,
    /// Configured `area_km2` value (area km2).
    pub area_km2: u32,
}

/// Complete resolved country record exposed on click/hover and inside `world_map::CountryCard`.
/// Extensible via `custom_fields` so consumers can attach arbitrary domain data per country.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CountryInfo {
    /// Configured `name` value (name).
    pub name: String,
    /// Configured `iso2` value (iso2).
    pub iso2: String,
    /// Configured `iso3` value (iso3).
    pub iso3: String,
    /// Configured `flag` value (flag).
    pub flag: String,
    /// Configured `capital` value (capital).
    pub capital: String,
    /// Configured `continent` value (continent).
    pub continent: Continent,
    /// Configured `subregion` value (subregion).
    pub subregion: String,
    /// Configured `currency_code` value (currency code).
    pub currency_code: String,
    /// Configured `currency_symbol` value (currency symbol).
    pub currency_symbol: String,
    /// Configured `dial_code` value (dial code).
    pub dial_code: String,
    /// Configured `utc_offset` value (utc offset).
    pub utc_offset: String,
    /// Configured `area_km2` value (area km2).
    pub area_km2: Option<u32>,
    /// Configured `centroid_lon` value (centroid lon).
    pub centroid_lon: f64,
    /// Configured `centroid_lat` value (centroid lat).
    pub centroid_lat: f64,
    /// Configured `metric_value` value (metric value).
    pub metric_value: Option<f64>,
    /// Configured `custom_fields` value (custom fields).
    pub custom_fields: Vec<(String, String)>,
}

/// Converts a 2-letter ASCII ISO-3166 country code (e.g. `"MY"`, `"BR"`) into its Unicode flag emoji.
#[must_use]
pub fn iso2_to_flag(iso2: &str) -> String {
    let bytes = iso2.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1].is_ascii_alphabetic() {
        let a = char::from_u32(0x1F1E6 + u32::from(bytes[0].to_ascii_uppercase() - b'A'));
        let b = char::from_u32(0x1F1E6 + u32::from(bytes[1].to_ascii_uppercase() - b'A'));
        if let (Some(c1), Some(c2)) = (a, b) {
            let mut s = String::with_capacity(8);
            s.push(c1);
            s.push(c2);
            return s;
        }
    }
    "🌐".to_string()
}

/// Infers a coarse continent from `(lon, lat)` for countries without an explicit metadata entry.
pub fn infer_continent(lon: f64, lat: f64) -> Continent {
    if lat < -60.0 {
        Continent::Antarctica
    } else if lon < -30.0 {
        if lat >= 12.5 { Continent::NorthAmerica } else { Continent::SouthAmerica }
    } else if lon >= 112.0 && lat < -10.0 {
        Continent::Oceania
    } else if (-25.0..=52.0).contains(&lon) && lat < 35.0 {
        Continent::Africa
    } else if (-25.0..=45.0).contains(&lon) && lat >= 35.0 {
        Continent::Europe
    } else {
        Continent::Asia
    }
}
