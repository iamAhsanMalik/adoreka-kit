//! Serializable column visibility, pinning, and width layout snapshots.

use std::collections::{HashMap, HashSet};

/// Serializable column layout state (hidden keys, pinned keys, and pixel widths).
///
/// Storage persistence (`window.localStorage`) is intentionally kept outside
/// `adoreka-grid-core` so this crate stays pure Rust with zero WASM/DOM deps.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct GridLayout {
    /// Hidden column keys.
    pub hidden: Vec<String>,
    /// Pinned (sticky-left) column keys.
    pub pinned: Vec<String>,
    /// Custom column widths in pixels as `(column_key, width_px)` pairs.
    pub widths: Vec<(String, f64)>,
}

impl GridLayout {
    /// Builds a deterministic snapshot from live signal collections.
    pub fn from_maps<K: AsRef<str>>(
        hidden: &HashSet<K>,
        pinned: &HashSet<K>,
        widths: &HashMap<K, f64>,
    ) -> Self {
        let mut h: Vec<String> = hidden.iter().map(|k| k.as_ref().to_string()).collect();
        h.sort();
        let mut p: Vec<String> = pinned.iter().map(|k| k.as_ref().to_string()).collect();
        p.sort();
        let mut w: Vec<(String, f64)> = widths
            .iter()
            .filter(|&(_, &v)| v.is_finite() && v > 0.0)
            .map(|(k, v)| (k.as_ref().to_string(), *v))
            .collect();
        w.sort_by(|a, b| a.0.cmp(&b.0));
        Self { hidden: h, pinned: p, widths: w }
    }

    /// Encodes this layout into a compact deterministic string (`h=...;p=...;w=...`).
    pub fn encode(&self) -> String {
        let h = self.hidden.join(",");
        let p = self.pinned.join(",");
        let w =
            self.widths.iter().map(|(k, v)| format!("{k}:{v:.1}")).collect::<Vec<_>>().join(",");
        format!("h={h};p={p};w={w}")
    }

    /// Decodes a string previously produced by [`GridLayout::encode`].
    pub fn decode(raw: &str) -> Self {
        let mut layout = Self::default();
        for part in raw.split(';') {
            if let Some(rest) = part.strip_prefix("h=") {
                layout.hidden = split_keys(rest);
            } else if let Some(rest) = part.strip_prefix("p=") {
                layout.pinned = split_keys(rest);
            } else if let Some(rest) = part.strip_prefix("w=") {
                layout.widths = rest
                    .split(',')
                    .filter_map(|item| {
                        let (k, v) = item.split_once(':')?;
                        let px = v.parse::<f64>().ok()?;
                        if k.is_empty() || !px.is_finite() || px <= 0.0 {
                            return None;
                        }
                        Some((k.to_string(), px))
                    })
                    .collect();
            }
        }
        layout
    }

    /// Returns `true` if `key` is currently hidden.
    pub fn is_hidden(&self, key: &str) -> bool {
        self.hidden.iter().any(|k| k == key)
    }

    /// Returns `true` if `key` is currently pinned.
    pub fn is_pinned(&self, key: &str) -> bool {
        self.pinned.iter().any(|k| k == key)
    }

    /// Returns the custom pixel width stored for `key`, if any.
    pub fn width_of(&self, key: &str) -> Option<f64> {
        self.widths.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    }

    /// Toggles visibility for `key`.
    pub fn toggle_hidden(&mut self, key: &str) {
        toggle_key(&mut self.hidden, key);
    }

    /// Toggles pinned state for `key`.
    pub fn toggle_pin(&mut self, key: &str) {
        toggle_key(&mut self.pinned, key);
    }

    /// Stores a positive finite custom pixel width for `key`, ignoring invalid values.
    pub fn set_width(&mut self, key: &str, width_px: f64) {
        if key.is_empty() || !width_px.is_finite() || width_px <= 0.0 {
            return;
        }
        if let Some((_, existing)) = self.widths.iter_mut().find(|(k, _)| k == key) {
            *existing = width_px;
        } else {
            self.widths.push((key.to_string(), width_px));
            self.widths.sort_by(|a, b| a.0.cmp(&b.0));
        }
    }

    /// Removes any custom width override for `key`.
    pub fn clear_width(&mut self, key: &str) {
        self.widths.retain(|(k, _)| k != key);
    }
}

fn split_keys(raw: &str) -> Vec<String> {
    raw.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()
}

fn toggle_key(list: &mut Vec<String>, key: &str) {
    if let Some(pos) = list.iter().position(|k| k == key) {
        list.remove(pos);
    } else if !key.is_empty() {
        list.push(key.to_string());
        list.sort();
    }
}
