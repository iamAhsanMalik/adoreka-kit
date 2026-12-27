//! Static WCAG 2.2 AA & WAI-ARIA accessibility guardrails for Rust/RSX files.
//!
//! Catches high-signal AI accessibility regressions at pre-PR / CI time:
//! - Positive `tabindex` (`> 0`), which breaks natural keyboard navigation order (WCAG 2.4.3).
//! - `auto_rotate: true` defaults in docs/demo pages (WCAG 2.2.2 Pause, Stop, Hide).
//! - `img { ... }` RSX elements missing an `alt:` attribute (WCAG 1.1.1 Non-text Content).
//! - Clickable `div`/`span` elements in library crates (`src/`, `crates/`) missing `role:` or a
//!   keyboard handler (`onkeydown:` / `onkeyup:` / `onkeypress:`) (WCAG 2.1.1 Keyboard).

use std::path::Path;

/// Runs static RSX accessibility checks on a single `.rs` file.
pub fn check_rust_a11y(root: &Path, path: &Path, raw: &str, code: &str, errors: &mut Vec<String>) {
    let rel = display_rel(root, path);
    if rel.starts_with("xtask/") {
        return;
    }

    check_positive_tabindex(&rel, raw, code, errors);

    if rel.starts_with("preview/src/pages/") {
        check_auto_rotate_default(&rel, code, errors);
    }

    check_img_alt(&rel, code, errors);

    if rel.starts_with("src/") || rel.starts_with("crates/") {
        check_clickable_non_interactive(&rel, code, errors);
    }
}

fn check_positive_tabindex(rel: &str, raw: &str, code: &str, errors: &mut Vec<String>) {
    let raw_lines: Vec<&str> = raw.lines().collect();
    for (idx, code_line) in code.lines().enumerate() {
        let raw_line = raw_lines.get(idx).copied().unwrap_or("");
        if raw_line.trim_start().starts_with("//") {
            continue;
        }
        if !code_line.contains("tabindex") && !raw_line.contains("\"tabindex\"") {
            continue;
        }
        if has_positive_tabindex_value(raw_line) {
            errors.push(format!(
                "{rel}:{} sets a positive `tabindex` (> 0); use `0` or `-1` to preserve natural keyboard order (WCAG 2.4.3).",
                idx + 1
            ));
        }
    }
}

fn has_positive_tabindex_value(line: &str) -> bool {
    let mut rest = line;
    while let Some(pos) = rest.find("tabindex") {
        let after = &rest[pos + "tabindex".len()..];
        let trimmed = after.strip_prefix('"').unwrap_or(after).trim_start();
        if let Some(after_colon) = trimmed.strip_prefix(':') {
            let val = after_colon.trim_start().trim_start_matches('"');
            let digits: String = val.chars().take_while(char::is_ascii_digit).collect();
            if let Ok(num) = digits.parse::<u32>()
                && num > 0
            {
                return true;
            }
        }
        rest = after;
    }
    false
}

fn check_auto_rotate_default(rel: &str, code: &str, errors: &mut Vec<String>) {
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains("auto_rotate:true") {
        errors.push(format!(
            "{rel} sets `auto_rotate: true` (default to `false` with an explicit pause/play control per WCAG 2.2.2)."
        ));
    }
}

fn check_img_alt(rel: &str, code: &str, errors: &mut Vec<String>) {
    for (line_no, props) in extract_rsx_element_top_props(code, "img") {
        if !contains_prop_key(&props, "alt") {
            errors.push(format!(
                "{rel}:{line_no} renders `img {{ ... }}` without an `alt:` attribute (use `alt: \"\"` for decorative images; WCAG 1.1.1)."
            ));
        }
    }
}

fn check_clickable_non_interactive(rel: &str, code: &str, errors: &mut Vec<String>) {
    for tag in ["div", "span"] {
        for (line_no, props) in extract_rsx_element_top_props(code, tag) {
            if !contains_prop_key(&props, "onclick") {
                continue;
            }
            let has_role = contains_prop_key(&props, "role");
            let has_key = contains_prop_key(&props, "onkeydown")
                || contains_prop_key(&props, "onkeyup")
                || contains_prop_key(&props, "onkeypress");
            if !has_role || !has_key {
                errors.push(format!(
                    "{rel}:{line_no} attaches `onclick:` to `<{tag}>` without both `role:` and keyboard handler (`onkeydown:`/`onkeyup:`); prefer `<button>` or add WAI-ARIA role + keyboard support (WCAG 2.1.1)."
                ));
            }
        }
    }
}

/// Extracts `(1-based line, top-level property text)` for RSX `<tag> { ... }` blocks.
fn extract_rsx_element_top_props(code: &str, tag: &str) -> Vec<(usize, String)> {
    let bytes = code.as_bytes();
    let mut results = Vec::new();
    let mut offset = 0;

    while let Some(rel_pos) = code[offset..].find(tag) {
        let start = offset + rel_pos;
        let end = start + tag.len();
        offset = end;

        if start > 0 && is_ident_or_path_byte(bytes[start - 1]) {
            continue;
        }
        if end < bytes.len() && is_ident_byte(bytes[end]) {
            continue;
        }

        let after = &code[end..];
        let ws_len = after.len() - after.trim_start().len();
        let brace_pos = end + ws_len;
        if brace_pos >= bytes.len() || bytes[brace_pos] != b'{' {
            continue;
        }

        let line_no = code[..start].bytes().filter(|&b| b == b'\n').count() + 1;
        let top_props = collect_top_level_block(&code[brace_pos + 1..]);
        results.push((line_no, top_props));
    }

    results
}

fn collect_top_level_block(after_open: &str) -> String {
    let mut depth: usize = 1;
    let mut out = String::new();
    for ch in after_open.chars() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth == 1 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn contains_prop_key(props: &str, key: &str) -> bool {
    let bytes = props.as_bytes();
    let mut offset = 0;
    while let Some(rel_pos) = props[offset..].find(key) {
        let start = offset + rel_pos;
        let end = start + key.len();
        offset = end;
        let left_ok = start == 0 || !is_ident_byte(bytes[start - 1]);
        if !left_ok {
            continue;
        }
        if props[end..].trim_start().starts_with(':') {
            return true;
        }
    }
    false
}

const fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

const fn is_ident_or_path_byte(b: u8) -> bool {
    is_ident_byte(b) || b == b':' || b == b'.'
}

fn display_rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::{check_clickable_non_interactive, check_img_alt, has_positive_tabindex_value};

    #[test]
    fn flags_positive_tabindex_but_allows_zero_and_negative() {
        assert!(has_positive_tabindex_value("tabindex: \"1\","));
        assert!(has_positive_tabindex_value("tabindex: 2,"));
        assert!(has_positive_tabindex_value("\"tabindex\": \"1\","));
        assert!(has_positive_tabindex_value("\"tabindex\": 3,"));
        assert!(has_positive_tabindex_value("\"tabindex\" : \"5\","));
        assert!(!has_positive_tabindex_value("tabindex: \"0\","));
        assert!(!has_positive_tabindex_value("\"tabindex\": \"0\","));
        assert!(!has_positive_tabindex_value("tabindex: \"-1\","));
        assert!(!has_positive_tabindex_value("\"tabindex\": \"-1\","));
        assert!(!has_positive_tabindex_value("tabindex: -1,"));
    }

    #[test]
    fn check_positive_tabindex_catches_quoted_attribute() {
        let mut errs = Vec::new();
        super::check_positive_tabindex(
            "demo.rs",
            "rsx! { div { \"tabindex\": \"1\" } }",
            "rsx! { div {   :   } }",
            &mut errs,
        );
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn flags_img_without_alt_and_accepts_img_with_alt() {
        let mut errs = Vec::new();
        check_img_alt("test.rs", "rsx! { img { src: x } }", &mut errs);
        assert_eq!(errs.len(), 1);

        let mut ok = Vec::new();
        check_img_alt("test.rs", "rsx! { img { src: x, alt: y } }", &mut ok);
        assert_eq!(ok, Vec::<String>::new());
    }

    #[test]
    fn flags_clickable_div_without_role_or_keyboard_but_allows_child_button() {
        let mut bad = Vec::new();
        check_clickable_non_interactive(
            "crates/ui/foo.rs",
            "rsx! { div { onclick: move |_| {} } }",
            &mut bad,
        );
        assert_eq!(bad.len(), 1);

        let mut good_child = Vec::new();
        check_clickable_non_interactive(
            "crates/ui/foo.rs",
            "rsx! { div { class: x, button { onclick: move |_| {} } } }",
            &mut good_child,
        );
        assert_eq!(good_child, Vec::<String>::new());

        let mut good_aria = Vec::new();
        check_clickable_non_interactive(
            "crates/ui/foo.rs",
            "rsx! { div { role: x, onclick: move |_| {}, onkeydown: move |_| {} } }",
            &mut good_aria,
        );
        assert_eq!(good_aria, Vec::<String>::new());
    }
}
