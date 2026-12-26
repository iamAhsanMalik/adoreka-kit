//! Source-grounded API reference data, interactive `WorldMap` datasets, and code snippets
//! for the Charts & `WorldMap` pillar docs pages.

pub mod chart_api;
pub mod snippets;
pub mod tokens_a11y;
pub mod world_map_api;
pub mod world_map_data;

/// Row describing a CSS custom property token in dark and light themes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TokenRow {
    /// CSS variable name (e.g. `--dx-chart-surface`).
    pub token: &'static str,
    /// Dark theme hex value.
    pub dark: &'static str,
    /// Light theme hex value.
    pub light: &'static str,
    /// Where the token is applied.
    pub usage: &'static str,
}

/// Row describing a keyboard shortcut inside a chart or map component.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct KeyRow {
    /// Key combination label.
    pub key: &'static str,
    /// Component scope that handles the key.
    pub scope: &'static str,
    /// Resulting behavior.
    pub behavior: &'static str,
}

/// Row describing a semantic `data-*` attribute hook.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DataAttrRow {
    /// HTML/SVG attribute name.
    pub attr: &'static str,
    /// Possible attribute values.
    pub values: &'static str,
    /// Element/part that exposes the attribute.
    pub target: &'static str,
    /// Human-readable description.
    pub desc: &'static str,
}
