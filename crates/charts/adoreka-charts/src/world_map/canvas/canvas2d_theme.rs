//! Light/dark theme detection and scoped CSS custom-property resolution for `world_map` `Canvas2D`.

use std::borrow::Cow;

use adoreka_charts_core::world_map::MapTheme;
use web_sys::Element;

/// Detects whether the closest scoped theme container (or document root) is in light mode.
pub(super) fn is_light_document_theme(anchor: Option<&Element>) -> bool {
    if let Some(el) = anchor
        && let Ok(Some(themed)) = el.closest("[data-theme]")
        && let Some(t) = themed.get_attribute("data-theme")
    {
        return t.trim().eq_ignore_ascii_case("light");
    }
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    if let Some(root) = doc.document_element() {
        if let Some(t) = root.get_attribute("data-theme") {
            return t.trim().eq_ignore_ascii_case("light");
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

fn read_var_on(style: Option<&web_sys::CssStyleDeclaration>, name: &str) -> Option<String> {
    let val = style?.get_property_value(name).ok()?;
    let trimmed = val.trim();
    (!trimmed.is_empty() && !trimmed.starts_with("var(")).then(|| trimmed.to_owned())
}

/// Resolves a CSS color or `var(...)` expression against the map element's computed style
/// (inheriting from any scoped `.adoreka-styled` or `[data-theme]` ancestor).
pub(super) fn resolve_css_color<'a>(
    color: &'a str,
    anchor: Option<&Element>,
    light_mode: bool,
) -> Cow<'a, str> {
    let Some(inner) = color.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) else {
        return Cow::Borrowed(color);
    };
    let win = web_sys::window();
    let style = win.as_ref().and_then(|w| {
        if let Some(el) = anchor {
            w.get_computed_style(el).ok().flatten()
        } else {
            w.document()
                .and_then(|d| d.document_element())
                .and_then(|root| w.get_computed_style(&root).ok().flatten())
        }
    });
    let var_name = inner.split(',').next().map_or(inner, str::trim);
    if let Some(resolved) = read_var_on(style.as_ref(), var_name) {
        return Cow::Owned(resolved);
    }
    if let Some((_, rest)) = inner.split_once(',') {
        let rest_trimmed = rest.trim();
        if !rest_trimmed.is_empty() {
            return Cow::Owned(resolve_css_color(rest_trimmed, anchor, light_mode).into_owned());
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
}

/// Returns `(foreground, halo)` label colors for `Canvas2D` respecting scoped CSS variables.
pub(super) fn resolve_label_colors(
    theme: MapTheme,
    anchor: Option<&Element>,
    light_mode: bool,
) -> (String, String) {
    let (default_fg, default_halo) = if is_light_map_theme(theme, light_mode) {
        ("rgba(15,23,42,0.92)", "rgba(255,255,255,0.88)")
    } else {
        ("rgba(248,250,252,0.94)", "rgba(15,23,42,0.86)")
    };
    let fg_expr = format!("var(--kit-map-label-fg, var(--dx-map-label-fg, {default_fg}))");
    let halo_expr = format!("var(--kit-map-label-halo, var(--dx-map-label-halo, {default_halo}))");
    let fg = resolve_css_color(&fg_expr, anchor, light_mode).into_owned();
    let halo = resolve_css_color(&halo_expr, anchor, light_mode).into_owned();
    (fg, halo)
}
