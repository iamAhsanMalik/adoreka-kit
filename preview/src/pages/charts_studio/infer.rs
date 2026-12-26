//! Column type inference and chart / `WorldMap` data builder for Data Studio.

use std::collections::HashMap;

use adoreka_kit::prelude::*;

use super::parser::DataTable;

/// Visualization mode active inside Data Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioMode {
    Chart,
    WorldMapChoropleth,
    WorldMapMarkers,
}

/// Inferred semantic type for a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    Numeric,
    DateTime,
    Category,
}

impl ColumnKind {
    /// Short badge label.
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Numeric => "Number",
            Self::DateTime => "Date",
            Self::Category => "Category",
        }
    }
}

/// Inferred metadata for one column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnProfile {
    pub index: usize,
    pub name: String,
    pub kind: ColumnKind,
}

/// Compiled visual inputs produced from a parsed table.
#[derive(Debug, Clone, Default)]
pub struct BuiltStudioData {
    pub series: Vec<ChartSeries>,
    pub candles: Vec<Candle>,
    pub waterfall_totals: Vec<usize>,
    pub country_values: HashMap<String, f64>,
    pub markers: Vec<MapMarker>,
}

/// Parses formatted numeric strings like `"$1,250.50"`, `"42%"`, or `"-18.2"`.
pub fn parse_num(raw: &str) -> Option<f64> {
    let cleaned =
        raw.trim().trim_start_matches(['$', '€', '£', '¥']).trim_end_matches('%').replace(',', "");
    if cleaned.is_empty() {
        return None;
    }
    cleaned.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Resolves country names, ISO-2/ISO-3 codes, and common aliases to canonical Natural Earth names.
pub fn resolve_country(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let names = country_names();
    if let Some(&exact) = names.iter().find(|n| n.eq_ignore_ascii_case(trimmed)) {
        return Some(exact);
    }
    if trimmed.len() == 2 || trimmed.len() == 3 {
        for &name in &names {
            if let Some(meta) = country_meta(name)
                && (meta.iso2.eq_ignore_ascii_case(trimmed)
                    || meta.iso3.eq_ignore_ascii_case(trimmed))
            {
                return Some(name);
            }
        }
    }
    let target = match trimmed.to_ascii_lowercase().as_str() {
        "us" | "usa" | "united states" => Some("United States of America"),
        "uk" | "britain" => Some("United Kingdom"),
        "uae" => Some("United Arab Emirates"),
        _ => None,
    }?;
    names.iter().copied().find(|n| n.eq_ignore_ascii_case(target))
}

/// Infers semantic column types for every header in `table`.
pub fn profile_columns(table: &DataTable) -> Vec<ColumnProfile> {
    table
        .headers
        .iter()
        .enumerate()
        .map(|(idx, name)| {
            let mut non_empty = 0usize;
            let mut numeric = 0usize;
            let mut date_like = 0usize;
            for row in &table.rows {
                let cell = row.get(idx).map_or("", String::as_str).trim();
                if cell.is_empty() {
                    continue;
                }
                non_empty += 1;
                if parse_num(cell).is_some() {
                    numeric += 1;
                } else if parse_timestamp_ms(cell).is_some() {
                    date_like += 1;
                }
            }
            let kind = if non_empty > 0 && numeric * 10 >= non_empty * 8 {
                ColumnKind::Numeric
            } else if non_empty > 0 && date_like * 10 >= non_empty * 8 {
                ColumnKind::DateTime
            } else {
                ColumnKind::Category
            };
            ColumnProfile { index: idx, name: name.clone(), kind }
        })
        .collect()
}

/// Suggests the best visualization mode based on column names and types.
pub fn suggest_mode(profiles: &[ColumnProfile]) -> (StudioMode, ChartKind) {
    let lower: Vec<String> = profiles.iter().map(|p| p.name.to_ascii_lowercase()).collect();
    if lower.iter().any(|n| n == "lat" || n == "latitude")
        && lower.iter().any(|n| n == "lon" || n == "lng" || n == "longitude")
    {
        return (StudioMode::WorldMapMarkers, ChartKind::Bar);
    }
    if lower.iter().any(|n| n.contains("country") || n == "iso" || n == "iso2") {
        return (StudioMode::WorldMapChoropleth, ChartKind::Bar);
    }
    if ["open", "high", "low", "close"].iter().all(|k| lower.iter().any(|n| n == k)) {
        return (StudioMode::Chart, ChartKind::Candlestick);
    }
    if lower.iter().any(|n| n == "type" || n == "delta") {
        return (StudioMode::Chart, ChartKind::Waterfall);
    }
    (StudioMode::Chart, ChartKind::Area)
}

/// Builds chart series, candles, waterfall anchors, choropleth values, or map markers.
pub fn build_studio_data(
    table: &DataTable,
    profiles: &[ColumnProfile],
    mode: StudioMode,
    chart_kind: ChartKind,
) -> BuiltStudioData {
    let mut out = BuiltStudioData::default();
    let find = |keys: &[&str]| {
        profiles
            .iter()
            .find(|p| keys.contains(&p.name.to_ascii_lowercase().as_str()))
            .map(|p| p.index)
    };

    match mode {
        StudioMode::WorldMapChoropleth => {
            let c_idx = find(&["country", "iso", "iso2"]).unwrap_or(0);
            let v_idx =
                profiles.iter().find(|p| p.kind == ColumnKind::Numeric).map_or(1, |p| p.index);
            for row in &table.rows {
                let raw_c = row.get(c_idx).map_or("", String::as_str);
                let raw_v = row.get(v_idx).map_or("", String::as_str);
                if let (Some(c), Some(v)) = (resolve_country(raw_c), parse_num(raw_v)) {
                    out.country_values.insert(c.to_owned(), v);
                }
            }
        }
        StudioMode::WorldMapMarkers => {
            let lbl_idx = find(&["node", "label", "name"]).unwrap_or(0);
            let lat_idx = find(&["lat", "latitude"]).unwrap_or(1);
            let lon_idx = find(&["lon", "lng", "longitude"]).unwrap_or(2);
            let val_idx = find(&["requests", "value", "count"]);
            let st_idx = find(&["status"]);
            for (i, row) in table.rows.iter().enumerate() {
                let (Some(lat), Some(lon)) = (
                    row.get(lat_idx).and_then(|s| parse_num(s)),
                    row.get(lon_idx).and_then(|s| parse_num(s)),
                ) else {
                    continue;
                };
                let label = row.get(lbl_idx).map_or("Node", String::as_str);
                let mut m = MapMarker::new(format!("m-{i}"), label, lon, lat);
                if let Some(v) = val_idx.and_then(|vi| row.get(vi)).and_then(|s| parse_num(s)) {
                    m = m.with_value(v);
                }
                if let Some(st) = st_idx.and_then(|si| row.get(si)) {
                    let status = match st.to_ascii_lowercase().as_str() {
                        "degraded" => MarkerStatus::Degraded,
                        "outage" => MarkerStatus::Outage,
                        _ => MarkerStatus::Healthy,
                    };
                    m = m.with_status(status);
                }
                out.markers.push(m);
            }
        }
        StudioMode::Chart if chart_kind == ChartKind::Candlestick => {
            let (oi, hi, li, ci) = (
                find(&["open"]).unwrap_or(1),
                find(&["high"]).unwrap_or(2),
                find(&["low"]).unwrap_or(3),
                find(&["close"]).unwrap_or(4),
            );
            for row in &table.rows {
                let lbl = row.first().map_or("", String::as_str);
                if let (Some(o), Some(h), Some(l), Some(c)) = (
                    row.get(oi).and_then(|s| parse_num(s)),
                    row.get(hi).and_then(|s| parse_num(s)),
                    row.get(li).and_then(|s| parse_num(s)),
                    row.get(ci).and_then(|s| parse_num(s)),
                ) {
                    out.candles.push(Candle::new(lbl, o, h, l, c));
                }
            }
        }
        StudioMode::Chart => {
            let x_idx =
                profiles.iter().find(|p| p.kind != ColumnKind::Numeric).map_or(0, |p| p.index);
            let type_idx = find(&["type"]);
            let y_cols: Vec<_> =
                profiles.iter().filter(|p| p.kind == ColumnKind::Numeric).collect();
            for yc in y_cols {
                let mut pts = Vec::new();
                for (r_idx, row) in table.rows.iter().enumerate() {
                    let lbl = row.get(x_idx).map_or("", String::as_str);
                    let val = row.get(yc.index).and_then(|s| parse_num(s)).unwrap_or(0.0);
                    if chart_kind == ChartKind::Waterfall
                        && let Some(ti) = type_idx
                        && matches!(
                            row.get(ti).map(|s| s.to_ascii_lowercase()).as_deref(),
                            Some("subtotal" | "total")
                        )
                    {
                        out.waterfall_totals.push(r_idx);
                    }
                    pts.push(DataPoint::new(lbl, val));
                }
                out.series.push(ChartSeries::new(&yc.name, pts));
            }
        }
    }
    out
}
