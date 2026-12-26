//! Minimal zero-dependency TOML section and field parser for `Cargo.toml` guardrails.

use std::collections::BTreeMap;

/// Parses a TOML document into `section_name -> lines` (comments stripped).
pub fn parse_sections(raw: &str) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current = String::new();

    for raw_line in raw.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') && !line.starts_with("[[") {
            current = line[1..line.len() - 1].trim().to_string();
            map.entry(current.clone()).or_default();
        } else {
            map.entry(current.clone()).or_default().push(line.to_string());
        }
    }

    map
}

/// Splits a `key = value` line into `(trimmed_key, trimmed_value)`.
pub fn split_kv(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    let key = k.trim().trim_matches('"');
    if key.is_empty() { None } else { Some((key, v.trim())) }
}

/// Returns `true` if an inline TOML dependency table defines a `git = ...` field.
pub fn contains_git_field(val: &str) -> bool {
    val.split(['{', '}', ','])
        .any(|part| part.split_once('=').is_some_and(|(k, _)| k.trim() == "git"))
}

/// Returns `true` if an inline TOML dependency table declares `workspace = true`.
pub fn contains_workspace_true(val: &str) -> bool {
    val.split(['{', '}', ',']).any(|part| {
        part.split_once('=').is_some_and(|(k, v)| k.trim() == "workspace" && v.trim() == "true")
    })
}

/// Extracts all double-quoted string items from a TOML snippet.
pub fn extract_quoted_items(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else {
            break;
        };
        out.push(after[..end].to_string());
        rest = &after[end + 1..];
    }
    out
}

/// Extracts a string array assigned to `key = [...]` (single-line or multi-line).
pub fn extract_array_for_key(text: &str, key: &str) -> Vec<String> {
    for line in text.lines() {
        if let Some((k, _)) = split_kv(line)
            && k == key
            && let Some(pos) = text.find(line)
        {
            let rest = &text[pos + key.len()..];
            let Some(open) = rest.find('[') else {
                return Vec::new();
            };
            let inside = &rest[open + 1..];
            let Some(close) = inside.find(']') else {
                return Vec::new();
            };
            return extract_quoted_items(&inside[..close]);
        }
    }
    Vec::new()
}

fn strip_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    for (idx, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_double => escaped = true,
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::{contains_git_field, contains_workspace_true, extract_quoted_items};

    #[test]
    fn detects_git_and_workspace_fields() {
        assert!(contains_git_field(r#"{ version = "0.1", git = "https://example.com/a" }"#));
        assert!(!contains_git_field(r#"{ version = "0.1", features = ["git-like"] }"#));
        assert!(contains_workspace_true(r"{ workspace = true, optional = true }"));
    }

    #[test]
    fn extracts_feature_items() {
        let items = extract_quoted_items(r#"["ui", "styled"]"#);
        assert_eq!(items, vec!["ui", "styled"]);
    }
}
