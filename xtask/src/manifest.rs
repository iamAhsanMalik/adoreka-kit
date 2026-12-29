//! Workspace `Cargo.toml` manifest guardrails.
//!
//! Enforces across the entire monorepo (including glob members like `crates/charts/*`):
//! - Unix LF line endings on every workspace member `Cargo.toml`.
//! - `[lints] workspace = true` on every workspace member.
//! - Zero `git` dependencies and zero `dx-docs-kit`/`preview` coupling in publishable crates.
//! - Explicit `include` or `exclude` packaging filter on publishable crates.
//! - Pure-headless publishable crates (no `styled` features and no `.css` assets under publishable crate directories).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::manifest_headless::{STYLED_TOKENS, check_publishable_pure_headless};
use crate::toml_lite::{
    contains_git_field, contains_workspace_true, extract_array_for_key, extract_quoted_items,
    parse_sections, split_kv,
};

const HEADLESS_FEATURES: &[&str] = &[
    "ui",
    "ui-core",
    "ui-forms",
    "ui-data",
    "ui-media",
    "ui-sound",
    "ui-enterprise",
    "ui-full",
    "charts",
    "charts-cartesian",
    "charts-polar",
    "charts-candlestick",
    "charts-canvas",
    "charts-world-map",
    "charts-serde",
    "charts-full",
    "data-grid",
    "data-grid-serde",
    "data-grid-full",
    "full",
];

const FORBIDDEN_LIB_DEPS: &[&str] = &["dx-docs-kit", "preview", "adoreka-components"];

/// Validates root and all workspace member `Cargo.toml` manifests against architecture rules.
pub fn check_workspace_manifests(root: &Path, errors: &mut Vec<String>) {
    let root_manifest = root.join("Cargo.toml");
    let Ok(raw) = read_lf_manifest(&root_manifest, "Cargo.toml", errors) else {
        return;
    };

    let root_sections = parse_sections(&raw);
    let ws_git_deps = collect_workspace_git_deps(&root_sections);

    check_headless_feature_isolation(&root_sections, errors);

    let members = resolve_workspace_members(root, &root_sections, errors);
    for (member_label, manifest_path) in members {
        let sections = if member_label == "." {
            root_sections.clone()
        } else {
            let rel = format!("{member_label}/Cargo.toml");
            let Ok(member_raw) = read_lf_manifest(&manifest_path, &rel, errors) else {
                continue;
            };
            parse_sections(&member_raw)
        };

        check_lints_inheritance(&member_label, &sections, errors);

        if is_publishable_crate(&sections) {
            check_publishable_dependencies(&member_label, &sections, &ws_git_deps, errors);
            check_package_metadata(&member_label, &sections, errors);
            check_publishable_pure_headless(root, &member_label, &sections, errors);
        }
    }
}

fn read_lf_manifest(path: &Path, label: &str, errors: &mut Vec<String>) -> Result<String, ()> {
    let Ok(bytes) = fs::read(path) else {
        errors.push(format!("Unable to read {label}"));
        return Err(());
    };
    if bytes.contains(&b'\r') {
        errors.push(format!("{label} contains CRLF (\\r\\n) line endings; Unix LF is required."));
    }
    String::from_utf8(bytes).map_err(|_| {
        errors.push(format!("{label} is not valid UTF-8."));
    })
}

fn collect_workspace_git_deps(sections: &BTreeMap<String, Vec<String>>) -> BTreeSet<String> {
    let mut ws_git_deps = BTreeSet::new();
    if let Some(lines) = sections.get("workspace.dependencies") {
        for line in lines {
            if let Some((key, val)) = split_kv(line)
                && contains_git_field(val)
            {
                ws_git_deps.insert(key.to_string());
            }
        }
    }
    ws_git_deps
}

fn resolve_workspace_members(
    root: &Path,
    sections: &BTreeMap<String, Vec<String>>,
    errors: &mut Vec<String>,
) -> Vec<(String, PathBuf)> {
    let Some(ws_lines) = sections.get("workspace") else {
        errors.push("Root Cargo.toml is missing [workspace].".to_string());
        return Vec::new();
    };

    let joined = ws_lines.join("\n");
    let patterns = extract_array_for_key(&joined, "members");
    if patterns.is_empty() {
        errors.push("Root Cargo.toml [workspace] has no `members` entries.".to_string());
        return Vec::new();
    }

    let mut resolved = Vec::new();
    for pattern in patterns {
        if let Some(prefix) = pattern.strip_suffix("/*") {
            expand_glob_members(root, &pattern, prefix, &mut resolved, errors);
        } else {
            let manifest = if pattern == "." {
                root.join("Cargo.toml")
            } else {
                root.join(&pattern).join("Cargo.toml")
            };
            if manifest.is_file() {
                resolved.push((pattern, manifest));
            } else {
                errors.push(format!("Workspace member '{pattern}' is missing Cargo.toml."));
            }
        }
    }
    resolved
}

fn expand_glob_members(
    root: &Path,
    pattern: &str,
    prefix: &str,
    resolved: &mut Vec<(String, PathBuf)>,
    errors: &mut Vec<String>,
) {
    let parent = root.join(prefix);
    let Ok(entries) = fs::read_dir(&parent) else {
        errors.push(format!("Workspace member glob '{pattern}' directory does not exist."));
        return;
    };
    let mut matched = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        let manifest = dir.join("Cargo.toml");
        if dir.is_dir() && manifest.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            matched.push((format!("{prefix}/{name}"), manifest));
        }
    }
    matched.sort_by(|a, b| a.0.cmp(&b.0));
    resolved.extend(matched);
}

fn is_publishable_crate(sections: &BTreeMap<String, Vec<String>>) -> bool {
    let Some(pkg_lines) = sections.get("package") else {
        return false;
    };
    !pkg_lines
        .iter()
        .any(|line| split_kv(line).is_some_and(|(k, v)| k == "publish" && v.trim() == "false"))
}

fn check_lints_inheritance(
    member: &str,
    sections: &BTreeMap<String, Vec<String>>,
    errors: &mut Vec<String>,
) {
    let inherits_lints = sections.get("lints").is_some_and(|lines| {
        lines
            .iter()
            .any(|line| split_kv(line).is_some_and(|(k, v)| k == "workspace" && v.trim() == "true"))
    });
    if !inherits_lints {
        errors.push(format!(
            "Workspace member '{member}' Cargo.toml must declare `[lints] workspace = true`."
        ));
    }
}

fn check_publishable_dependencies(
    member: &str,
    sections: &BTreeMap<String, Vec<String>>,
    ws_git_deps: &BTreeSet<String>,
    errors: &mut Vec<String>,
) {
    for (section, lines) in sections {
        if !is_dependency_section(section) {
            continue;
        }
        for line in lines {
            let Some((dep, val)) = split_kv(line) else {
                continue;
            };
            if FORBIDDEN_LIB_DEPS.contains(&dep) {
                errors.push(format!(
                    "Publishable crate '{member}' [{section}] must not depend on '{dep}'."
                ));
            }
            if contains_git_field(val) {
                errors.push(format!(
                    "Publishable crate '{member}' [{section}] dependency '{dep}' uses git (forbidden for crates.io)."
                ));
            }
            if contains_workspace_true(val) && ws_git_deps.contains(dep) {
                errors.push(format!(
                    "Publishable crate '{member}' [{section}] dependency '{dep}' inherits a git workspace dependency (forbidden for crates.io)."
                ));
            }
        }
    }
}

fn check_package_metadata(
    member: &str,
    sections: &BTreeMap<String, Vec<String>>,
    errors: &mut Vec<String>,
) {
    let Some(pkg_lines) = sections.get("package") else {
        return;
    };

    let has_filter = pkg_lines
        .iter()
        .filter_map(|line| split_kv(line).map(|(k, _)| k))
        .any(|k| k == "include" || k == "exclude");
    if !has_filter {
        errors.push(format!(
            "Publishable crate '{member}' [package] must specify `include` or `exclude` for clean crates.io packaging."
        ));
    }

    let joined = pkg_lines.join("\n");
    let keywords = extract_array_for_key(&joined, "keywords");
    if !keywords.is_empty() && keywords.first().map(String::as_str) != Some("dioxus") {
        errors.push(format!(
            "Publishable crate '{member}' [package] `keywords` should place \"dioxus\" first for crates.io discoverability."
        ));
    }
}

fn check_headless_feature_isolation(
    sections: &BTreeMap<String, Vec<String>>,
    errors: &mut Vec<String>,
) {
    let Some(lines) = sections.get("features") else {
        errors.push("Root Cargo.toml is missing a [features] section.".to_string());
        return;
    };

    for line in lines {
        let Some((feature, val)) = split_kv(line) else {
            continue;
        };
        if !HEADLESS_FEATURES.contains(&feature) {
            continue;
        }
        for item in extract_quoted_items(val) {
            if STYLED_TOKENS.contains(&item.as_str()) {
                errors.push(format!(
                    "Headless feature '{feature}' pulls in styled feature '{item}' (violates headless-first contract)."
                ));
            }
        }
    }
}

fn is_dependency_section(section: &str) -> bool {
    if matches!(section, "dependencies" | "dev-dependencies" | "build-dependencies") {
        return true;
    }
    section.starts_with("target.")
        && (section.ends_with(".dependencies")
            || section.ends_with(".dev-dependencies")
            || section.ends_with(".build-dependencies"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_standard_and_target_dependency_sections() {
        assert!(is_dependency_section("dependencies"));
        assert!(is_dependency_section("dev-dependencies"));
        assert!(is_dependency_section("target.'cfg(target_arch = \"wasm32\")'.dependencies"));
        assert!(!is_dependency_section("package"));
        assert!(!is_dependency_section("features"));
    }

    #[test]
    fn flags_headless_feature_pulling_styled_token() {
        let mut sections = BTreeMap::new();
        sections.insert(
            "features".to_string(),
            vec!["ui = [\"adoreka-headless\", \"ui-styled\"]".to_string()],
        );
        let mut errors = Vec::new();
        check_headless_feature_isolation(&sections, &mut errors);
        assert!(errors.iter().any(|e| e.contains("Headless feature 'ui'")));
    }

    #[test]
    fn flags_styled_feature_on_publishable_crate() {
        let mut sections = BTreeMap::new();
        sections.insert("features".to_string(), vec!["styled = []".to_string()]);
        let mut errors = Vec::new();
        check_publishable_pure_headless(Path::new("."), ".", &sections, &mut errors);
        assert!(errors.iter().any(|e| e.contains("must remain pure headless")));
    }

    #[test]
    fn allows_clean_headless_feature_definitions() {
        let mut sections = BTreeMap::new();
        sections.insert("features".to_string(), vec!["ui = [\"adoreka-headless\"]".to_string()]);
        let mut errors = Vec::new();
        check_headless_feature_isolation(&sections, &mut errors);
        assert_eq!(errors, Vec::<String>::new());
    }
}
