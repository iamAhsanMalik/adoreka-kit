//! URL and XML attribute sanitization helpers shared by headless primitives.

/// Returns `true` when `url` matches an explicitly allowlisted safe scheme or relative path.
#[cfg(any(feature = "core", feature = "data", feature = "media", feature = "enterprise"))]
pub(crate) fn is_safe_url(
    url: &str,
    allow_blob: bool,
    allow_mailto: bool,
    allow_hash: bool,
) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.bytes().any(|b| b <= 0x1F || b == 0x7F) {
        return false;
    }
    if trimmed.starts_with("//")
        || trimmed.starts_with("/\\")
        || trimmed.starts_with("\\/")
        || trimmed.starts_with("\\\\")
    {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    let is_safe_blob = lower.starts_with("blob:https://")
        || lower.starts_with("blob:http://")
        || lower.starts_with("blob:null/");
    lower.starts_with("https://")
        || lower.starts_with("http://")
        || (allow_blob && is_safe_blob)
        || (allow_mailto && lower.starts_with("mailto:"))
        || (allow_hash && trimmed.starts_with('#'))
        || trimmed.starts_with('/')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
}

/// Validates a resource, media, or PDF URL, permitting `http(s)`, safe `blob:`, and relative paths.
#[cfg(any(feature = "media", feature = "enterprise"))]
pub(crate) fn sanitize_resource_url(url: &str) -> Option<String> {
    let trimmed = url.trim();
    is_safe_url(trimmed, true, false, false).then(|| trimmed.to_owned())
}

/// Validates a navigation hyperlink URL, permitting `http(s)`, `mailto:`, `#`, and relative paths.
#[cfg(any(feature = "core", feature = "enterprise"))]
pub(crate) fn sanitize_href(url: &str) -> Option<String> {
    let trimmed = url.trim();
    is_safe_url(trimmed, false, true, true).then(|| trimmed.to_owned())
}

/// Escapes special characters for safe interpolation inside quoted XML/SVG attribute values.
#[cfg(feature = "data")]
pub(crate) fn escape_xml_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}
