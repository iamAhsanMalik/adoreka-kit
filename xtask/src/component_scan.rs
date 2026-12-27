//! Enforces the 120-line body cap on Dioxus `#[component]` functions.
//!
//! Proc-macro expansion hides component bodies from `clippy::too_many_lines`, so `xtask` scans
//! the brace-balanced body of every `#[component]` function directly.

const MAX_COMPONENT_LINES: usize = 120;

/// Returns `true` when `line` carries a Dioxus `#[component]` or qualified `#[...::component]` attribute.
fn has_component_attr(line: &str) -> bool {
    let mut rest = line;
    while let Some(start) = rest.find("#[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(']') else {
            break;
        };
        let inner: String = after[..end].chars().filter(|c| !c.is_whitespace()).collect();
        if inner == "component" || inner.ends_with("::component") {
            return true;
        }
        rest = &after[end + 1..];
    }
    false
}

/// Checks every `#[component]` function body in `code_lines` against `MAX_COMPONENT_LINES`.
pub fn check_component_line_cap(
    rel: &str,
    raw_lines: &[&str],
    code_lines: &[&str],
    errors: &mut Vec<String>,
) {
    for (idx, line) in code_lines.iter().enumerate() {
        if !has_component_attr(line) {
            continue;
        }
        let has_justified_allow = (idx.saturating_sub(3)..idx).any(|i| {
            let prev =
                i.checked_sub(1).and_then(|p| raw_lines.get(p).copied()).map_or("", str::trim);
            code_lines.get(i).is_some_and(|c| c.contains("too_many_lines"))
                && prev.starts_with("//")
        });
        let fn_line = if line.contains("fn ") {
            idx
        } else {
            let Some(found) = (idx + 1..code_lines.len()).find(|&k| {
                let t = code_lines.get(k).map_or("", |l| l.trim());
                !t.is_empty() && !t.starts_with('#')
            }) else {
                continue;
            };
            found
        };
        if !code_lines.get(fn_line).is_some_and(|d| d.contains("fn ")) {
            continue;
        }
        let Some((start, end)) = fn_body_span(code_lines, fn_line) else {
            continue;
        };
        let span = end - start + 1;
        if span > MAX_COMPONENT_LINES && !has_justified_allow {
            errors.push(format!(
                "{rel}:{} `#[component]` body spans {span} lines (limit {MAX_COMPONENT_LINES}). Split into smaller components or helpers.",
                fn_line + 1
            ));
        }
    }
}

fn fn_body_span(code_lines: &[&str], fn_line: usize) -> Option<(usize, usize)> {
    let (mut pd, mut sp, mut start) = (0isize, false, None);
    'sig: for (k, l) in code_lines.iter().enumerate().skip(fn_line) {
        for ch in l.chars() {
            match ch {
                '(' => {
                    pd += 1;
                    sp = true;
                }
                ')' => pd -= 1,
                '{' if sp && pd == 0 => {
                    start = Some(k);
                    break 'sig;
                }
                _ => {}
            }
        }
    }
    let start = start?;
    let mut depth = 0isize;
    for (k, l) in code_lines.iter().enumerate().skip(start) {
        for ch in l.chars() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
            }
        }
        if depth <= 0 {
            return Some((start, k));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::check_component_line_cap;

    #[test]
    fn flags_oversized_component_functions() {
        let mut lines = vec!["#[component]", "pub fn Big() -> Element {"];
        lines.extend(std::iter::repeat_n("    let x = 1;", 120));
        lines.push("}");
        let mut errors = Vec::new();
        check_component_line_cap("demo.rs", &lines, &lines, &mut errors);
        assert!(errors.iter().any(|e| e.contains("limit 120")));

        let mut ok_lines = vec!["#[component]", "pub fn Small() -> Element {"];
        ok_lines.extend(std::iter::repeat_n("    let x = 1;", 20));
        ok_lines.push("}");
        let mut ok_errors = Vec::new();
        check_component_line_cap("demo.rs", &ok_lines, &ok_lines, &mut ok_errors);
        assert_eq!(ok_errors, Vec::<String>::new());
    }

    #[test]
    fn detects_qualified_and_inline_component_attrs() {
        let mut q_lines = vec!["#[dioxus::prelude::component]", "pub fn Qualified() -> Element {"];
        q_lines.extend(std::iter::repeat_n("    let x = 1;", 120));
        q_lines.push("}");
        let mut q_errors = Vec::new();
        check_component_line_cap("demo.rs", &q_lines, &q_lines, &mut q_errors);
        assert!(q_errors.iter().any(|e| e.contains("limit 120")));

        let mut i_lines = vec!["#[component] pub fn Inline() -> Element {"];
        i_lines.extend(std::iter::repeat_n("    let x = 1;", 120));
        i_lines.push("}");
        let mut i_errors = Vec::new();
        check_component_line_cap("demo.rs", &i_lines, &i_lines, &mut i_errors);
        assert!(i_errors.iter().any(|e| e.contains("limit 120")));
    }
}
