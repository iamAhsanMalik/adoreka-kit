//! Headless primitive invariants for `crates/ui/adoreka-headless/src/`.
//!
//! Guards against inverted `merge_attributes` argument ordering (where base attrs overwrite
//! caller-supplied attrs) and panicking signal borrows inside `use_drop` closures in `core/`
//! and `primitives/portal.rs`.

const UNSAFE_DROP_METHODS: &[&str] = &["write", "set", "peek"];

/// Checks headless-only invariants on a file under `crates/ui/adoreka-headless/src/`.
pub fn check_headless_file(
    rel: &str,
    raw_lines: &[&str],
    code_lines: &[&str],
    errors: &mut Vec<String>,
) {
    let _ = raw_lines;
    check_merge_attributes_order(rel, code_lines, errors);
    if rel.starts_with("crates/ui/adoreka-headless/src/core/")
        || rel == "crates/ui/adoreka-headless/src/primitives/portal.rs"
    {
        check_use_drop_safety(rel, code_lines, errors);
    }
}

fn check_merge_attributes_order(rel: &str, code_lines: &[&str], errors: &mut Vec<String>) {
    let mut compact = String::new();
    let mut line_starts = Vec::with_capacity(code_lines.len());
    for (idx, line) in code_lines.iter().enumerate() {
        line_starts.push((compact.len(), idx + 1));
        compact.extend(line.chars().filter(|c| !c.is_whitespace()));
    }
    let needle = "merge_attributes(vec![props.attributes,";
    let mut offset = 0usize;
    while let Some(slice) = compact.get(offset..)
        && let Some(pos) = slice.find(needle)
    {
        let abs = offset + pos;
        let prev = compact.get(..abs).and_then(|s| s.bytes().next_back());
        if prev.is_none_or(|b| !is_ident_byte(b)) {
            let line_no =
                line_starts.iter().rev().find(|(start, _)| *start <= abs).map_or(1, |(_, n)| *n);
            errors.push(format!(
                "{rel}:{line_no} passes `props.attributes` first to `merge_attributes`; place base attrs first so caller attributes win."
            ));
        }
        offset = abs + needle.len();
    }
}

fn check_use_drop_safety(rel: &str, code_lines: &[&str], errors: &mut Vec<String>) {
    let mut drop_depth = 0usize;
    for (idx, line) in code_lines.iter().enumerate() {
        let mut rest = *line;
        while !rest.is_empty() {
            if drop_depth == 0 {
                let Some(after) = find_use_drop_start(rest) else { break };
                drop_depth = 1;
                rest = after;
            }
            let (inside, remaining, new_depth) = consume_balanced_parens(rest, drop_depth);
            drop_depth = new_depth;
            for method in UNSAFE_DROP_METHODS {
                if contains_dot_call(inside, method) {
                    errors.push(format!(
                        "{rel}:{} calls `.{method}(...)` inside `use_drop`; use `try_write`/`try_peek` instead.",
                        idx + 1
                    ));
                }
            }
            rest = remaining;
        }
    }
}

fn find_use_drop_start(line: &str) -> Option<&str> {
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("use_drop") {
        let left_ok = before.bytes().next_back().is_none_or(|b| !is_ident_byte(b));
        if left_ok && let Some(inner) = after.trim_start().strip_prefix('(') {
            return Some(inner);
        }
        rest = after;
    }
    None
}

fn consume_balanced_parens(text: &str, mut depth: usize) -> (&str, &str, usize) {
    for (idx, ch) in text.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return (text.get(..idx).unwrap_or(text), text.get(idx + 1..).unwrap_or(""), 0);
                }
            }
            _ => {}
        }
    }
    (text, "", depth)
}

fn contains_dot_call(text: &str, method: &str) -> bool {
    let mut rest = text;
    while let Some((_, after_dot)) = rest.split_once('.') {
        if let Some(after_method) = after_dot.trim_start().strip_prefix(method)
            && after_method.trim_start().starts_with('(')
        {
            return true;
        }
        rest = after_dot;
    }
    false
}

const fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

#[cfg(test)]
mod tests {
    use super::check_headless_file;

    #[test]
    fn flags_single_and_multiline_inverted_merge_attributes() {
        let rel = "crates/ui/adoreka-headless/src/primitives/dialog.rs";
        let single = vec!["let m = merge_attributes(vec![props.attributes, base_attrs]);"];
        let mut errors = Vec::new();
        check_headless_file(rel, &single, &single, &mut errors);
        assert_eq!(errors.len(), 1);
        assert!(errors.iter().any(|e| e.contains(":1") && e.contains("merge_attributes")));

        let multi = vec![
            "let m = merge_attributes(",
            "    vec![",
            "        props.attributes,",
            "        base_attrs,",
            "    ],",
            ");",
        ];
        let mut multi_errors = Vec::new();
        check_headless_file(rel, &multi, &multi, &mut multi_errors);
        assert_eq!(multi_errors.len(), 1);
        assert!(multi_errors.iter().any(|e| e.contains(":1") && e.contains("merge_attributes")));
    }

    #[test]
    fn allows_valid_merge_attributes_order() {
        let rel = "crates/ui/adoreka-headless/src/primitives/progress.rs";
        let valid = vec!["let m = merge_attributes(vec![base_attrs, props.attributes]);"];
        let mut errors = Vec::new();
        check_headless_file(rel, &valid, &valid, &mut errors);
        assert_eq!(errors, Vec::<String>::new());
    }

    #[test]
    fn enforces_use_drop_safety_in_core_and_portal_only() {
        let core = "crates/ui/adoreka-headless/src/core/roving.rs";
        let portal = "crates/ui/adoreka-headless/src/primitives/portal.rs";
        let tree = "crates/ui/adoreka-headless/src/primitives/tree_view.rs";
        let bad = vec![
            "use_drop(move || {",
            "    ctx.portals.write().remove(&id);",
            "    slot.set(VNode::empty());",
            "    let _ = last.peek();",
            "});",
        ];
        for path in [core, portal] {
            let mut e = Vec::new();
            check_headless_file(path, &bad, &bad, &mut e);
            for m in [".write(...)", ".set(...)", ".peek(...)"] {
                assert!(e.iter().any(|s| s.contains(m)), "{path} missing {m}: {e:?}");
            }
        }
        let safe = vec![
            "use_drop(move || {",
            "    let _ = ctx.portals.try_write();",
            "    let _ = last.try_peek();",
            "});",
        ];
        let mut safe_e = Vec::new();
        check_headless_file(portal, &safe, &safe, &mut safe_e);
        assert_eq!(safe_e, Vec::<String>::new());
        let mut tree_e = Vec::new();
        check_headless_file(tree, &bad, &bad, &mut tree_e);
        assert_eq!(tree_e, Vec::<String>::new());
    }
}
