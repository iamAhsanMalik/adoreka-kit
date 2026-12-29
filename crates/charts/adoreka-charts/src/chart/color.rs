//! Pure-Rust CSS color parsing, alpha mixing (`rgba()` / `color-mix()`), and light/dark-safe
//! contrasting surface resolution shared by `Canvas2D` rendering, PNG export, and unit tests.

/// Applies an opacity factor `[0.0, 1.0]` to any resolved CSS color string for `Canvas2D` gradients.
#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
pub(crate) fn mix_color_with_alpha(color: &str, alpha: f64) -> String {
    let trimmed = color.trim();
    if trimmed.is_empty() {
        return "transparent".to_string();
    }
    let a = alpha.clamp(0.0, 1.0);
    if (a - 1.0).abs() < 1e-6 {
        return trimmed.to_string();
    }

    if let Some(hex) = trimmed.strip_prefix('#') {
        if hex.len() == 6
            && hex.is_ascii()
            && let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            )
        {
            return format!("rgba({r}, {g}, {b}, {a:.3})");
        }
        if hex.len() == 3
            && hex.is_ascii()
            && let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..1], 16),
                u8::from_str_radix(&hex[1..2], 16),
                u8::from_str_radix(&hex[2..3], 16),
            )
        {
            return format!("rgba({}, {}, {}, {a:.3})", r * 17, g * 17, b * 17);
        }
    }

    if let Some(inner) = trimmed.strip_prefix("rgb(").and_then(|s| s.strip_suffix(')'))
        && inner.contains(',')
    {
        return format!("rgba({inner}, {a:.3})");
    }

    if let Some(inner) = trimmed.strip_prefix("rgba(").and_then(|s| s.strip_suffix(')'))
        && inner.contains(',')
    {
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() == 4 {
            let base_a = parts[3].parse::<f64>().unwrap_or(1.0);
            return format!(
                "rgba({}, {}, {}, {:.3})",
                parts[0],
                parts[1],
                parts[2],
                (base_a * a).clamp(0.0, 1.0)
            );
        }
    }

    if let Some((r, g, b, base_a)) = parse_hsl_rgba(trimmed).or_else(|| parse_oklch_rgba(trimmed)) {
        return format!("rgba({r}, {g}, {b}, {:.3})", (base_a * a).clamp(0.0, 1.0));
    }

    format!("color-mix(in srgb, {trimmed} {:.1}%, transparent)", a * 100.0)
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn parse_unit_or_pct(s: &str, pct_scale: f64) -> Option<f64> {
    let t = s.trim();
    if t.eq_ignore_ascii_case("none") {
        return Some(0.0);
    }
    if let Some(p) = t.strip_suffix('%') {
        return p
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(|v| v * pct_scale / 100.0);
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn parse_angle_deg(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.eq_ignore_ascii_case("none") {
        return Some(0.0);
    }
    let deg = if let Some(v) = t.strip_suffix("deg") {
        v.trim().parse::<f64>().ok()?
    } else if let Some(v) = t.strip_suffix("rad") {
        v.trim().parse::<f64>().ok()?.to_degrees()
    } else if let Some(v) = t.strip_suffix("grad") {
        v.trim().parse::<f64>().ok()? * 0.9
    } else if let Some(v) = t.strip_suffix("turn") {
        v.trim().parse::<f64>().ok()? * 360.0
    } else {
        t.parse::<f64>().ok()?
    };
    deg.is_finite().then(|| deg.rem_euclid(360.0))
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn split_color_channels(inner: &str) -> (Vec<&str>, Option<&str>) {
    let mut slash = inner.splitn(2, '/');
    let head = slash.next().unwrap_or(inner).trim();
    let alpha_slash = slash.next().map(str::trim);
    let parts = if head.contains(',') {
        head.split(',').map(str::trim).collect::<Vec<_>>()
    } else {
        head.split_whitespace().collect::<Vec<_>>()
    };
    (parts, alpha_slash)
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn parse_hsl_rgba(color: &str) -> Option<(u8, u8, u8, f64)> {
    let inner = color
        .strip_prefix("hsla(")
        .or_else(|| color.strip_prefix("hsl("))
        .and_then(|s| s.strip_suffix(')'))?;
    let (parts, alpha_slash) = split_color_channels(inner);
    if parts.len() < 3 {
        return None;
    }
    let h = parse_angle_deg(parts[0])?;
    let s = parse_unit_or_pct(parts[1], 1.0)?.clamp(0.0, 1.0);
    let l = parse_unit_or_pct(parts[2], 1.0)?.clamp(0.0, 1.0);
    let a = alpha_slash
        .or_else(|| parts.get(3).copied())
        .and_then(|v| parse_unit_or_pct(v, 1.0))
        .unwrap_or(1.0)
        .clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let h_prime = h / 60.0;
    let x = c * (1.0 - (h_prime.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match h_prime as u8 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c * 0.5;
    let to_u8 = |v: f64| ((v + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    Some((to_u8(r1), to_u8(g1), to_u8(b1), a))
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn linear_to_srgb(v: f64) -> u8 {
    let x = v.clamp(0.0, 1.0);
    let s = if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
    (s.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn parse_oklch_rgba(color: &str) -> Option<(u8, u8, u8, f64)> {
    let inner = color.strip_prefix("oklch(").and_then(|s| s.strip_suffix(')'))?;
    let (parts, alpha_slash) = split_color_channels(inner);
    if parts.len() < 3 {
        return None;
    }
    let l = parse_unit_or_pct(parts[0], 1.0)?.clamp(0.0, 1.0);
    let c = parse_unit_or_pct(parts[1], 0.4)?.max(0.0);
    let h_rad = parse_angle_deg(parts[2])?.to_radians();
    let a = alpha_slash.and_then(|v| parse_unit_or_pct(v, 1.0)).unwrap_or(1.0).clamp(0.0, 1.0);
    let oa = c * h_rad.cos();
    let ob = c * h_rad.sin();
    let l_ = l + 0.396_337_777_4 * oa + 0.215_803_757_3 * ob;
    let m_ = l - 0.105_561_345_8 * oa - 0.063_854_172_8 * ob;
    let s_ = l - 0.089_484_177_5 * oa - 1.291_485_548 * ob;
    let (lc, mc, sc) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.076_741_662_1 * lc - 3.307_711_591_3 * mc + 0.230_969_929_2 * sc;
    let g = -1.268_438_004_6 * lc + 2.609_757_401_1 * mc - 0.341_319_396_5 * sc;
    let b = -0.004_196_086_3 * lc - 0.703_418_614_7 * mc + 1.707_614_701 * sc;
    Some((linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b), a))
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
pub(crate) fn parse_rgb_channels(color: &str) -> Option<(f64, f64, f64)> {
    let trimmed = color.trim();
    if let Some(hex) = trimmed.strip_prefix('#') {
        if hex.len() == 6 && hex.is_ascii() {
            let r = f64::from(u8::from_str_radix(&hex[0..2], 16).ok()?);
            let g = f64::from(u8::from_str_radix(&hex[2..4], 16).ok()?);
            let b = f64::from(u8::from_str_radix(&hex[4..6], 16).ok()?);
            return Some((r, g, b));
        }
        if hex.len() == 3 && hex.is_ascii() {
            let r = f64::from(u8::from_str_radix(&hex[0..1], 16).ok()? * 17);
            let g = f64::from(u8::from_str_radix(&hex[1..2], 16).ok()? * 17);
            let b = f64::from(u8::from_str_radix(&hex[2..3], 16).ok()? * 17);
            return Some((r, g, b));
        }
    }
    if let Some(inner) = trimmed
        .strip_prefix("rgba(")
        .or_else(|| trimmed.strip_prefix("rgb("))
        .and_then(|s| s.strip_suffix(')'))
    {
        let channels = inner.split('/').next().unwrap_or(inner).trim();
        let mut it = if channels.contains(',') {
            channels.split(',').map(str::trim).collect::<Vec<_>>()
        } else {
            channels.split_whitespace().collect::<Vec<_>>()
        }
        .into_iter();
        let r = it.next()?.parse::<f64>().ok()?;
        let g = it.next()?.parse::<f64>().ok()?;
        let b = it.next()?.parse::<f64>().ok()?;
        return Some((r, g, b));
    }
    if let Some((r, g, b, _)) = parse_hsl_rgba(trimmed).or_else(|| parse_oklch_rgba(trimmed)) {
        return Some((f64::from(r), f64::from(g), f64::from(b)));
    }
    None
}

#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
fn is_opaque_css_bg(color: &str) -> bool {
    let trimmed = color.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("transparent") {
        return false;
    }
    if let Some(inner) = trimmed.strip_prefix("rgba(").and_then(|s| s.strip_suffix(')')) {
        let mut parts = inner.split(',').map(str::trim);
        if let Some(a_str) = parts.nth(3)
            && let Ok(a) = a_str.parse::<f64>()
        {
            return a > 0.05;
        }
    }
    if let Some((_, _, _, a)) = parse_hsl_rgba(trimmed).or_else(|| parse_oklch_rgba(trimmed)) {
        return a > 0.05;
    }
    true
}

/// Picks a readable surface fill color for PNG export when `--dx-chart-surface` is unset or
/// transparent, using foreground luminance to distinguish light vs dark themes.
#[cfg(any(all(target_arch = "wasm32", feature = "canvas"), test))]
pub(crate) fn pick_contrasting_surface_color(
    explicit_surface: Option<&str>,
    bg_color: Option<&str>,
    fg_color: &str,
) -> String {
    if let Some(surf) = explicit_surface.map(str::trim).filter(|s| !s.is_empty()) {
        return surf.to_string();
    }
    if let Some(bg) = bg_color.map(str::trim).filter(|s| is_opaque_css_bg(s)) {
        return bg.to_string();
    }
    if let Some((r, g, b)) = parse_rgb_channels(fg_color) {
        let luminance = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0;
        if luminance < 0.5 {
            return "#ffffff".to_string();
        }
    }
    "#09090b".to_string()
}

#[cfg(test)]
mod tests {
    use super::{mix_color_with_alpha, pick_contrasting_surface_color};

    #[test]
    fn color_alpha_mixing_handles_hex_rgb_oklch_lab_and_named() {
        assert_eq!(mix_color_with_alpha("#6366f1", 0.36), "rgba(99, 102, 241, 0.360)");
        assert_eq!(mix_color_with_alpha("#f0a", 0.5), "rgba(255, 0, 170, 0.500)");
        assert_eq!(mix_color_with_alpha("rgb(10, 20, 30)", 0.25), "rgba(10, 20, 30, 0.250)");
        assert_eq!(mix_color_with_alpha("rgba(10, 20, 30, 0.5)", 0.5), "rgba(10, 20, 30, 0.250)");
        assert_eq!(
            mix_color_with_alpha("rgb(99 102 241)", 0.3),
            "color-mix(in srgb, rgb(99 102 241) 30.0%, transparent)"
        );
        let oklch_mixed = mix_color_with_alpha("oklch(0.65 0.2 260)", 0.36);
        assert!(
            oklch_mixed.starts_with("rgba(") && oklch_mixed.ends_with(", 0.360)"),
            "{oklch_mixed}"
        );
        assert_eq!(mix_color_with_alpha("hsl(0, 100%, 50%)", 0.5), "rgba(255, 0, 0, 0.500)");
        assert_eq!(
            mix_color_with_alpha("hsla(120, 100%, 50%, 0.5)", 0.5),
            "rgba(0, 255, 0, 0.250)"
        );
        assert_eq!(
            mix_color_with_alpha("hsl(240deg 100% 50% / 50%)", 0.5),
            "rgba(0, 0, 255, 0.250)"
        );
        assert_eq!(mix_color_with_alpha("red", 0.4), "color-mix(in srgb, red 40.0%, transparent)");
        assert_eq!(mix_color_with_alpha("oklch(0.65 0.2 260)", 1.0), "oklch(0.65 0.2 260)");
        assert_eq!(
            pick_contrasting_surface_color(None, Some("transparent"), "oklch(0.2 0.02 260)"),
            "#ffffff"
        );
        assert_eq!(
            pick_contrasting_surface_color(None, Some("transparent"), "hsl(0, 0%, 10%)"),
            "#ffffff"
        );
        assert_eq!(
            pick_contrasting_surface_color(None, Some("oklch(0.95 0 0 / 0)"), "hsl(0, 0%, 95%)"),
            "#09090b"
        );
    }

    #[test]
    fn contrasting_surface_color_is_readable_on_light_and_dark_themes() {
        assert_eq!(
            pick_contrasting_surface_color(Some("#111114"), Some("rgb(255, 255, 255)"), "#000"),
            "#111114"
        );
        assert_eq!(
            pick_contrasting_surface_color(None, Some("rgb(248, 250, 252)"), "rgb(15, 23, 42)"),
            "rgb(248, 250, 252)"
        );
        assert_eq!(
            pick_contrasting_surface_color(None, Some("rgba(0, 0, 0, 0)"), "rgb(15, 23, 42)"),
            "#ffffff"
        );
        assert_eq!(
            pick_contrasting_surface_color(None, Some("transparent"), "rgb(250, 250, 250)"),
            "#09090b"
        );
        // CSS Color 4 space-separated rgb() and non-ASCII hex safety (no UTF-8 slice panic).
        assert_eq!(
            pick_contrasting_surface_color(None, Some("transparent"), "rgb(15 23 42)"),
            "#ffffff"
        );
        assert_eq!(
            mix_color_with_alpha("#aébcd", 0.5),
            "color-mix(in srgb, #aébcd 50.0%, transparent)"
        );
        assert_eq!(pick_contrasting_surface_color(None, Some("transparent"), "#aébcd"), "#09090b");
    }
}
