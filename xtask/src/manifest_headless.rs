//! Pure-headless manifest enforcement helpers for publishable workspace crates.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::toml_lite::split_kv;

/// Styled feature names forbidden on all publishable library crates.
pub(super) const STYLED_TOKENS: &[&str] =
    &["styled", "ui-styled", "charts-styled", "data-grid-styled"];

/// Verifies a publishable crate declares no `styled*` features and ships no `.css` files.
pub(super) fn check_publishable_pure_headless(
    root: &Path,
    member: &str,
    sections: &BTreeMap<String, Vec<String>>,
    errors: &mut Vec<String>,
) {
    if let Some(lines) = sections.get("features") {
        for line in lines {
            if let Some((feature, _)) = split_kv(line)
                && STYLED_TOKENS.contains(&feature)
            {
                errors.push(format!(
                    "Publishable crate '{member}' must remain pure headless and must not declare feature '{feature}'."
                ));
            }
        }
    }
    let dir = if member == "." { root.to_path_buf() } else { root.join(member) };
    if member != "." && has_css_file(&dir) {
        errors.push(format!(
            "Publishable crate '{member}' must not ship `.css` assets; keep demo styles under `preview/assets/` or internal `publish = false` crates."
        ));
    }
}

fn has_css_file(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            if has_css_file(&path) {
                return true;
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("css") {
            return true;
        }
    }
    false
}
