//! CSS layer isolation and Dioxus Blitz `@supports` guardrails.
//!
//! Enforces:
//! - Unix LF line endings on all `.css` files under `crates/` and `preview/assets/`.
//! - Zero `@layer dx-kit` overrides in consumer stylesheets.
//! - `@layer adoreka.` wrapping in opt-in component stylesheets (`crates/**/*.css` and
//!   `preview/assets/adoreka-*.css`).
//! - `@supports` guarding around `backdrop-filter:` and `color-mix(` for Blitz compatibility.

use std::fs;
use std::path::{Path, PathBuf};

/// Audits all workspace CSS files under `crates/` and `preview/assets/`.
pub fn check_workspace_css(root: &Path, errors: &mut Vec<String>) -> usize {
    let mut css_files = Vec::new();
    collect_css_recursive(&root.join("crates"), &mut css_files);
    collect_css_recursive(&root.join("preview").join("assets"), &mut css_files);
    css_files.sort();

    for path in &css_files {
        check_css_file(root, path, errors);
    }

    css_files.len()
}

fn check_css_file(root: &Path, path: &Path, errors: &mut Vec<String>) {
    let rel = display_rel(root, path);
    let Ok(bytes) = fs::read(path) else {
        errors.push(format!("Unable to read {rel}"));
        return;
    };
    if bytes.contains(&b'\r') {
        errors.push(format!("{rel} contains CRLF (\\r\\n) line endings; Unix LF is required."));
    }
    let Ok(raw) = String::from_utf8(bytes) else {
        errors.push(format!("{rel} is not valid UTF-8."));
        return;
    };

    let stripped = strip_css_comments(&raw);
    check_layer_rules(&rel, &stripped, errors);
    check_blitz_supports_guards(&rel, &stripped, errors);
    check_css_a11y(&rel, &stripped, errors);
}

fn check_layer_rules(rel: &str, css: &str, errors: &mut Vec<String>) {
    if css.contains("@layer dx-kit") {
        errors.push(format!("{rel} overrides `@layer dx-kit.*` (forbidden by AGENTS.md)."));
    }

    let is_component_sheet =
        rel.starts_with("crates/") || rel.starts_with("preview/assets/adoreka-");
    if is_component_sheet && !css.contains("@layer adoreka.") {
        errors.push(format!(
            "{rel} must wrap opt-in styles in `@layer adoreka.tokens, adoreka.components;`."
        ));
    }

    if rel.starts_with("crates/") && css.to_ascii_lowercase().contains("!important") {
        errors.push(format!(
            "{rel} uses `!important` in library CSS (forbidden so consumer apps can override `@layer adoreka.*` cleanly)."
        ));
    }
}

fn check_blitz_supports_guards(rel: &str, css: &str, errors: &mut Vec<String>) {
    let mut brace_depth: usize = 0;
    let mut supports_stack: Vec<usize> = Vec::new();
    let mut pending_supports = false;

    for (idx, line) in css.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        let trimmed = lower.trim();

        if trimmed.starts_with("@supports") {
            pending_supports = true;
        }

        let in_supports = !supports_stack.is_empty();
        if !in_supports && !pending_supports {
            if contains_css_property(&lower, "backdrop-filter") {
                errors.push(format!(
                    "{rel}:{} uses unguarded `backdrop-filter:` (wrap inside `@supports` for Dioxus Blitz compatibility).",
                    idx + 1
                ));
            }
            if lower.contains("color-mix(") {
                errors.push(format!(
                    "{rel}:{} uses unguarded `color-mix(` (provide a solid `--kit-*` fallback and wrap inside `@supports` for Dioxus Blitz).",
                    idx + 1
                ));
            }
        }

        for ch in line.chars() {
            match ch {
                '{' => {
                    brace_depth += 1;
                    if pending_supports {
                        supports_stack.push(brace_depth);
                        pending_supports = false;
                    }
                }
                '}' => {
                    if supports_stack.last().copied() == Some(brace_depth) {
                        supports_stack.pop();
                    }
                    brace_depth = brace_depth.saturating_sub(1);
                }
                _ => {}
            }
        }
    }
}

fn check_css_a11y(rel: &str, css: &str, errors: &mut Vec<String>) {
    let lower = css.to_ascii_lowercase();
    let compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();

    if (compact.contains("outline:none") || compact.contains("outline:0"))
        && !lower.contains(":focus-visible")
    {
        errors.push(format!(
            "{rel} removes focus outlines (`outline: none/0`) without defining a `:focus-visible` indicator (WCAG 2.4.7)."
        ));
    }

    if (lower.contains("@keyframes")
        || compact.contains("animation:")
        || compact.contains("animation-name:"))
        && !lower.contains("prefers-reduced-motion")
    {
        errors.push(format!(
            "{rel} defines CSS animations without a `@media (prefers-reduced-motion: reduce)` rule (WCAG 2.3.3)."
        ));
    }
}

fn contains_css_property(lower: &str, property: &str) -> bool {
    let mut rest = lower;
    while let Some(pos) = rest.find(property) {
        let after = &rest[pos + property.len()..];
        if after.trim_start().starts_with(':') {
            return true;
        }
        rest = after;
    }
    false
}

fn strip_css_comments(src: &str) -> String {
    let bytes = src.as_bytes();
    let mut out = String::with_capacity(bytes.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;

    while i < bytes.len() {
        if let Some(q) = quote {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                out.push('\\');
                i += 1;
                push_next_char(src, &mut i, &mut out);
                continue;
            }
            if bytes[i] == q {
                quote = None;
            }
            push_next_char(src, &mut i, &mut out);
            continue;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            quote = Some(bytes[i]);
            push_next_char(src, &mut i, &mut out);
        } else if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i = skip_css_comment(bytes, i + 2, &mut out);
        } else {
            push_next_char(src, &mut i, &mut out);
        }
    }

    out
}

fn push_next_char(src: &str, idx: &mut usize, out: &mut String) {
    if let Some(ch) = src[*idx..].chars().next() {
        out.push(ch);
        *idx += ch.len_utf8();
    } else {
        *idx = src.len();
    }
}

fn skip_css_comment(bytes: &[u8], mut i: usize, out: &mut String) -> usize {
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            out.push('\n');
            i += 1;
        } else if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
            return i + 2;
        } else {
            i += 1;
        }
    }
    i
}

fn collect_css_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if entry.file_name() == "target" || entry.file_name() == "node_modules" {
                continue;
            }
            collect_css_recursive(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("css") {
            out.push(path);
        }
    }
}

fn display_rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root).unwrap_or(path).to_string_lossy().replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::{check_blitz_supports_guards, strip_css_comments};

    #[test]
    fn flags_unguarded_backdrop_and_color_mix() {
        let mut errors = Vec::new();
        let css = ".card { backdrop-filter: blur(8px); background: color-mix(in srgb, red 50%, transparent); }";
        check_blitz_supports_guards("test.css", css, &mut errors);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn allows_supports_guarded_backdrop_and_color_mix() {
        let mut errors = Vec::new();
        let css = "\
.card { background: var(--kit-surface-1); }
@supports (backdrop-filter: blur(8px)) {
  .card { backdrop-filter: blur(8px); }
}
@supports (color: color-mix(in srgb, white 50%, black)) {
  .card { background: color-mix(in srgb, var(--kit-accent) 15%, transparent); }
}";
        check_blitz_supports_guards("test.css", css, &mut errors);
        assert_eq!(errors, Vec::<String>::new());
    }

    #[test]
    fn rejects_important_in_library_css() {
        let mut errors = Vec::new();
        super::check_layer_rules(
            "crates/ui/adoreka-components/assets/btn.css",
            "@layer adoreka.components { .btn { color: red !important; } }",
            &mut errors,
        );
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn enforces_focus_visible_and_reduced_motion_in_css() {
        let mut errs = Vec::new();
        super::check_css_a11y(
            "crates/ui/btn.css",
            ".btn:focus { outline: none; animation: spin 1s linear infinite; }",
            &mut errs,
        );
        assert_eq!(errs.len(), 2);

        let mut ok = Vec::new();
        super::check_css_a11y(
            "crates/ui/btn.css",
            ".btn:focus { outline: none; } .btn:focus-visible { outline: 2px solid blue; } @keyframes spin {} @media (prefers-reduced-motion: reduce) { .btn { animation: none; } }",
            &mut ok,
        );
        assert_eq!(ok, Vec::<String>::new());
    }

    #[test]
    fn strips_comments_without_shifting_lines() {
        let css = "/* backdrop-filter: blur(4px);\ncolor-mix(in srgb, a, b) */\n.ok {}";
        let stripped = strip_css_comments(css);
        assert_eq!(stripped.lines().count(), 3);
        assert!(!stripped.contains("backdrop-filter"));
    }

    #[test]
    fn preserves_css_strings_containing_comment_markers() {
        let css = ".icon::before { content: \"/*\"; } .card { backdrop-filter : blur(6px); }";
        let stripped = strip_css_comments(css);
        assert!(stripped.contains("content: \"/*\""));
        let mut errors = Vec::new();
        check_blitz_supports_guards("test.css", &stripped, &mut errors);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn flags_backdrop_filter_with_whitespace_before_colon() {
        let mut errors = Vec::new();
        check_blitz_supports_guards(
            "test.css",
            ".card { backdrop-filter\t : blur(8px); }",
            &mut errors,
        );
        assert_eq!(errors.len(), 1);
    }
}
