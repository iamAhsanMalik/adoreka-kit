//! Rust source file anti-slop scanner (file cap, forbidden APIs, lint suppressions, chart cap).

use std::fs;
use std::path::{Path, PathBuf};

use crate::{a11y_scan, component_scan, lexer};

const MAX_LINES: usize = 350;
const MAX_CHARTS_PER_PAGE: usize = 3;

const FORBIDDEN_LINTS: &[&str] = &[
    "warnings",
    "clippy::all",
    "clippy::pedantic",
    "clippy::unwrap_used",
    "clippy::expect_used",
    "clippy::panic",
    "unsafe_code",
    "missing_docs",
];

/// Audits a single `.rs` source file for line endings, length cap, forbidden APIs, and clippy attrs.
pub fn check_rust_file(
    root: &Path,
    path: &Path,
    errors: &mut Vec<String>,
    notes: &mut Vec<String>,
) {
    let rel = display_rel(root, path);
    let Ok(bytes) = fs::read(path) else {
        return errors.push(format!("Unable to read {rel}"));
    };
    if bytes.contains(&b'\r') {
        errors.push(format!("{rel} contains CRLF (\\r\\n) line endings (expected Unix LF)."));
    }
    let Ok(raw) = String::from_utf8(bytes) else {
        return errors.push(format!("{rel} is not valid UTF-8."));
    };

    let raw_lines: Vec<&str> = raw.lines().collect();
    let code = lexer::strip_comments_and_literals(&raw);
    let code_lines: Vec<&str> = code.lines().collect();

    check_forbidden_patterns(&rel, &code, errors);
    check_file_line_cap(&rel, &raw_lines, errors, notes);
    check_clippy_attributes(&rel, &raw_lines, &code_lines, errors);
    if !rel.contains("/tests/") && !rel.starts_with("tests/") {
        component_scan::check_component_line_cap(&rel, &raw_lines, &code_lines, errors);
    }
    a11y_scan::check_rust_a11y(root, path, &raw, &code, errors);
}

/// Ensures every page module under `preview/src/pages/` mounts at most 3 live charts/maps.
pub fn check_docs_hub_page_cap(root: &Path, errors: &mut Vec<String>) {
    let mut pages = Vec::new();
    collect_rs_recursive(&root.join("preview").join("src").join("pages"), &mut pages);
    pages.sort();

    for path in pages {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let code = lexer::strip_comments_and_literals(&raw);
        let count = count_component_mounts(&code, "chart::Root")
            + count_component_mounts(&code, "world_map::Root");
        if count > MAX_CHARTS_PER_PAGE {
            errors.push(format!(
                "{} mounts {count} live charts/maps (max {MAX_CHARTS_PER_PAGE} per AGENTS.md).",
                display_rel(root, &path)
            ));
        }
    }
}

/// Recursively collects `.rs` files under `dir`.
pub fn collect_rs_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if entry.file_name() == "target" {
                continue;
            }
            collect_rs_recursive(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn check_forbidden_patterns(rel: &str, code: &str, errors: &mut Vec<String>) {
    if code.contains("document::eval") || code.contains("dioxus_document::eval") {
        errors.push(format!("Forbidden document::eval found in {rel}"));
    }
    if code.contains("Box::leak")
        || code.contains("Vec::leak")
        || contains_method_call(code, ".leak")
    {
        errors.push(format!("Forbidden .leak()/Box::leak/Vec::leak found in {rel}"));
    }
    if contains_keyword(code, "unsafe") {
        errors.push(format!("Forbidden `unsafe` keyword found in {rel}"));
    }
}

fn check_file_line_cap(
    rel: &str,
    lines: &[&str],
    errors: &mut Vec<String>,
    notes: &mut Vec<String>,
) {
    if lines.len() <= MAX_LINES {
        return;
    }
    let has_justification = lines.iter().take(10).any(|line| {
        line.trim()
            .strip_prefix("//")
            .and_then(|rest| rest.trim().strip_prefix("ALLOW_LARGE_FILE:"))
            .is_some_and(|reason| !reason.trim().is_empty())
    });

    if has_justification {
        notes.push(format!("{rel} has {} lines (justified via ALLOW_LARGE_FILE).", lines.len()));
    } else {
        errors.push(format!(
            "{rel} has {} lines (limit {MAX_LINES}). Split into composite submodules or add `// ALLOW_LARGE_FILE: <reason>` in the top 10 lines.",
            lines.len()
        ));
    }
}

fn check_clippy_attributes(
    rel: &str,
    raw_lines: &[&str],
    code_lines: &[&str],
    errors: &mut Vec<String>,
) {
    let mut idx = 0usize;
    while idx < code_lines.len() {
        let compact: String = code_lines[idx].chars().filter(|c| !c.is_whitespace()).collect();
        if !has_lint_attr_start(&compact) {
            idx += 1;
            continue;
        }
        let start_idx = idx;
        let mut joined = compact;
        while !joined.contains(")]") && idx + 1 < code_lines.len() {
            idx += 1;
            joined.extend(code_lines[idx].chars().filter(|c| !c.is_whitespace()));
        }
        report_lint_suppressions(rel, start_idx, raw_lines, &joined, errors);
        idx += 1;
    }
}

fn has_lint_attr_start(compact: &str) -> bool {
    compact.contains("#[allow(")
        || compact.contains("#![allow(")
        || compact.contains("#[expect(")
        || compact.contains("#![expect(")
}

fn extract_lint_items(compact: &str) -> Vec<(&'static str, Vec<&str>)> {
    let prefixes = [
        ("#![allow(", "allow"),
        ("#[allow(", "allow"),
        ("#![expect(", "expect"),
        ("#[expect(", "expect"),
    ];
    let mut results = Vec::new();
    let mut offset = 0usize;
    while offset < compact.len() {
        let slice = &compact[offset..];
        let next = prefixes
            .iter()
            .filter_map(|(prefix, kind)| slice.find(prefix).map(|pos| (pos, *prefix, *kind)))
            .min_by_key(|(pos, _, _)| *pos);
        let Some((pos, prefix, kind)) = next else {
            break;
        };
        let inner_start = offset + pos + prefix.len();
        let Some(rel_end) = compact[inner_start..].find(')') else {
            break;
        };
        let inner = &compact[inner_start..inner_start + rel_end];
        let items = inner
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty() && !item.contains('='))
            .collect();
        results.push((kind, items));
        offset = inner_start + rel_end + 1;
    }
    results
}

fn report_lint_suppressions(
    rel: &str,
    start_idx: usize,
    raw_lines: &[&str],
    joined: &str,
    errors: &mut Vec<String>,
) {
    let prev = start_idx.checked_sub(1).and_then(|i| raw_lines.get(i)).map_or("", |s| s.trim());
    for (kind, items) in extract_lint_items(joined) {
        let mut needs_rationale = false;
        for item in items {
            if FORBIDDEN_LINTS.contains(&item) {
                errors.push(format!(
                    "{rel}:{} uses forbidden blanket lint suppression `{kind}({item})`.",
                    start_idx + 1
                ));
            }
            if item.starts_with("clippy::") {
                needs_rationale = true;
            }
        }
        if needs_rationale && !prev.starts_with("//") {
            errors.push(format!(
                "{rel}:{} has #[{kind}(clippy::...)] without a `//` rationale comment directly above it.",
                start_idx + 1
            ));
        }
    }
}

fn count_component_mounts(code: &str, component: &str) -> usize {
    let mut count = 0;
    let mut rest = code;
    while let Some(pos) = rest.find(component) {
        let after = &rest[pos + component.len()..];
        if after.trim_start().starts_with('{') {
            count += 1;
        }
        rest = after;
    }
    count
}

fn contains_method_call(code: &str, method: &str) -> bool {
    let mut rest = code;
    while let Some(pos) = rest.find(method) {
        let after = &rest[pos + method.len()..];
        if after.trim_start().starts_with('(') {
            return true;
        }
        rest = after;
    }
    false
}

fn contains_keyword(code: &str, keyword: &str) -> bool {
    let bytes = code.as_bytes();
    let klen = keyword.len();
    let mut offset = 0;
    while let Some(pos) = code[offset..].find(keyword) {
        let start = offset + pos;
        let end = start + klen;
        let left_ok = start == 0 || !is_ident_byte(bytes[start - 1]);
        let right_ok = end == bytes.len() || !is_ident_byte(bytes[end]);
        if left_ok && right_ok {
            return true;
        }
        offset = end;
    }
    false
}

const fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn display_rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::{contains_keyword, count_component_mounts};

    #[test]
    fn unsafe_keyword_ignores_forbid_unsafe_code_ident() {
        assert!(!contains_keyword("#![forbid(unsafe_code)]", "unsafe"));
        assert!(contains_keyword("unsafe { ptr::null() }", "unsafe"));
        assert!(contains_keyword("unsafe fn foo() {}", "unsafe"));
    }

    #[test]
    fn counts_chart_mounts_accurately() {
        let code = "chart::Root { a: 1 } world_map::Root\n{ b: 2 } chart::Root::default()";
        assert_eq!(count_component_mounts(code, "chart::Root"), 1);
        assert_eq!(count_component_mounts(code, "world_map::Root"), 1);
    }

    #[test]
    fn catches_multiline_forbidden_and_unjustified_allow_attributes() {
        let raw = vec!["#[allow(", "    clippy::all", ")]", "fn f() {}"];
        let mut errors = Vec::new();
        super::check_clippy_attributes("demo.rs", &raw, &raw, &mut errors);
        assert!(errors.iter().any(|e| e.contains("allow(clippy::all)")));
        assert!(errors.iter().any(|e| e.contains("rationale comment")));
    }

    #[test]
    fn catches_multi_item_allow_and_expect_lists() {
        let raw = vec![
            "#[allow(dead_code, clippy::unwrap_used)]",
            "#[expect(dead_code, clippy::cast_precision_loss)]",
            "fn f() {}",
        ];
        let mut errors = Vec::new();
        super::check_clippy_attributes("demo.rs", &raw, &raw, &mut errors);
        assert!(errors.iter().any(|e| e.contains("allow(clippy::unwrap_used)")));
        assert!(errors.iter().any(|e| e.contains("demo.rs:1") && e.contains("rationale comment")));
        assert!(errors.iter().any(|e| e.contains("demo.rs:2") && e.contains("rationale comment")));

        let justified = vec![
            "// Intentional numeric cast for SVG viewBox.",
            "#[allow(dead_code, clippy::cast_precision_loss)]",
        ];
        let mut ok_errors = Vec::new();
        super::check_clippy_attributes("demo.rs", &justified, &justified, &mut ok_errors);
        assert_eq!(ok_errors, Vec::<String>::new());

        let expect_bad = vec!["#[expect(warnings)]"];
        let mut expect_errors = Vec::new();
        super::check_clippy_attributes("demo.rs", &expect_bad, &expect_bad, &mut expect_errors);
        assert!(expect_errors.iter().any(|e| e.contains("expect(warnings)")));
    }
}
