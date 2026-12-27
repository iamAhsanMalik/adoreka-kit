//! Light/dark theme detection and CSS custom-property resolution for `world_map` Canvas2D.

use std::borrow::Cow;

use adoreka_charts_core::world_map::MapTheme;

pub(super) fn is_light_document_theme() -> bool {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    if let Some(root) = doc.document_element() {
        if let Some(t) = root.get_attribute("data-theme") {
            return t == "light";
        }
        if root.get_attribute("class").is_some_and(|c| c.split_whitespace().any(|w| w == "dark")) {
            return false;
        }
    }
    false
}

#[inline]
pub(super) fn is_light_map_theme(theme: MapTheme, light_mode: bool) -> bool {
    matches!(theme, MapTheme::AppleLight | MapTheme::Atlas)
        || (theme == MapTheme::Monochrome && light_mode)
}

pub(super) fn resolve_css_color<'a>(color: &'a str, light_mode: bool) -> Cow<'a, str> {
    if let Some(inner) = color.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        let var_name = inner.split(',').next().map(str::trim).unwrap_or(inner);
        if let Some(win) = web_sys::window()
            && let Some(root) = win.document().and_then(|d| d.document_element())
            && let Ok(Some(style)) = win.get_computed_style(&root)
            && let Ok(val) = style.get_property_value(var_name)
        {
            let trimmed = val.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("var(") {
                return Cow::Owned(trimmed.to_owned());
            }
        }
        let fallback = if color.contains("ocean") {
            if light_mode { "#e0f2fe" } else { "#0b1220" }
        } else if color.contains("land-stroke") {
            if light_mode { "#94a3b8" } else { "#475569" }
        } else if light_mode {
            "#f1f5f9"
        } else {
            "#1e293b"
        };
        Cow::Borrowed(fallback)
    } else {
        Cow::Borrowed(color)
    }
}
