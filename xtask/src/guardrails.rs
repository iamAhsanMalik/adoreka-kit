//! Repository structure, cross-platform hygiene, and commit-title guardrails.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{css_scan, manifest, rust_scan};

const REQUIRED_FILES: &[&str] = &[
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "GEMINI.md",
    ".gitattributes",
    ".cargo/config.toml",
    ".github/copilot-instructions.md",
    ".cursor/rules/00-core.mdc",
    ".cursor/rules/10-components.mdc",
    ".windsurf/rules/adoreka.md",
    "ROADMAP.md",
    "SECURITY.md",
    "CONTRIBUTING.md",
    "CODE_OF_CONDUCT.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "rustfmt.toml",
    "clippy.toml",
    "deny.toml",
    "llms.txt",
    "scripts/check_architecture.sh",
    "scripts/pre-pr.sh",
    "scripts/pre-pr.ps1",
    ".githooks/pre-push",
    "xtask/Cargo.toml",
];

const REQUIRED_PILLARS: &[&str] = &[
    "src/lib.rs",
    "src/prelude.rs",
    "src/charts/mod.rs",
    "src/ui/mod.rs",
    "src/data_grid/mod.rs",
    "src/styled/mod.rs",
];

const EXECUTABLE_SCRIPTS: &[&str] =
    &[".githooks/pre-push", "scripts/check_architecture.sh", "scripts/pre-pr.sh"];

const LF_ONLY_FILES: &[&str] = &[
    ".gitattributes",
    ".githooks/pre-push",
    "scripts/check_architecture.sh",
    "scripts/pre-pr.sh",
    "scripts/pre-pr.ps1",
    "Cargo.toml",
    "preview/Cargo.toml",
    "xtask/Cargo.toml",
    "rustfmt.toml",
    "clippy.toml",
    "deny.toml",
];

const COMMIT_TYPES: &[&str] =
    &["feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert"];

/// Summary produced when all guardrail checks succeed.
pub struct GuardrailReport {
    /// Total number of `.rs` source files scanned.
    pub rust_files_checked: usize,
    /// Non-fatal informational notes (for example, justified `ALLOW_LARGE_FILE` files).
    pub notes: Vec<String>,
}

/// Runs the complete architecture and anti-slop guardrail suite.
pub fn run_all(root: &Path) -> Result<GuardrailReport, Vec<String>> {
    let mut errors = Vec::new();
    let mut notes = Vec::new();

    check_required_files(root, &mut errors);
    check_canonical_pillars(root, &mut errors);
    manifest::check_workspace_manifests(root, &mut errors);
    check_lf_line_endings(root, &mut errors);
    check_git_executable_modes(root, &mut errors);

    let rs_files = collect_workspace_rust_files(root);
    for path in &rs_files {
        rust_scan::check_rust_file(root, path, &mut errors, &mut notes);
    }

    rust_scan::check_docs_hub_page_cap(root, &mut errors);
    let _css_checked = css_scan::check_workspace_css(root, &mut errors);

    if errors.is_empty() {
        Ok(GuardrailReport { rust_files_checked: rs_files.len(), notes })
    } else {
        Err(errors)
    }
}

/// Validates a PR title against Conventional Commits (`type(scope)!: description`).
pub fn is_conventional_commit_title(title: &str) -> bool {
    let Some((prefix, subject)) = title.split_once(": ") else {
        return false;
    };
    if subject.trim().is_empty() {
        return false;
    }
    let prefix = prefix.strip_suffix('!').unwrap_or(prefix);
    let (kind, scope) = match prefix.split_once('(') {
        Some((k, rest)) => {
            let Some(inner) = rest.strip_suffix(')') else {
                return false;
            };
            (k, Some(inner))
        }
        None => (prefix, None),
    };

    if !COMMIT_TYPES.contains(&kind) {
        return false;
    }

    match scope {
        None => true,
        Some(s) => {
            !s.is_empty()
                && s.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._/-".contains(&b))
        }
    }
}

fn check_required_files(root: &Path, errors: &mut Vec<String>) {
    for rel in REQUIRED_FILES {
        if !root.join(rel).is_file() {
            errors.push(format!("Missing required governance/config file: {rel}"));
        }
    }
}

fn check_canonical_pillars(root: &Path, errors: &mut Vec<String>) {
    for rel in REQUIRED_PILLARS {
        if !root.join(rel).is_file() {
            errors.push(format!("Missing canonical pillar module: {rel}"));
        }
    }

    let Ok(entries) = fs::read_dir(root.join("src")) else {
        errors.push("Unable to read src/ directory.".to_string());
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let name = entry.file_name();
            if name != "lib.rs" && name != "prelude.rs" {
                errors.push(format!(
                    "Stray file in src/ root (src/{}): place pillars/slices in dedicated directories.",
                    name.to_string_lossy()
                ));
            }
        }
    }
}

fn check_lf_line_endings(root: &Path, errors: &mut Vec<String>) {
    for rel in LF_ONLY_FILES {
        let path = root.join(rel);
        if let Ok(bytes) = fs::read(&path)
            && bytes.contains(&b'\r')
        {
            errors.push(format!(
                "{rel} contains CRLF (\\r\\n) line endings; Unix LF is required for cross-platform hooks and rustfmt."
            ));
        }
    }
}

fn check_git_executable_modes(root: &Path, errors: &mut Vec<String>) {
    if !root.join(".git").exists() {
        return;
    }

    let Ok(output) = Command::new("git")
        .args(["ls-files", "--stage", "--"])
        .args(EXECUTABLE_SCRIPTS)
        .current_dir(root)
        .output()
    else {
        return;
    };

    if !output.status.success() {
        return;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines() {
        let Some(mode) = line.split_whitespace().next() else {
            continue;
        };
        let path = line.split('\t').nth(1).unwrap_or("");
        if mode != "100755" && !path.is_empty() {
            errors.push(format!(
                "{path} has git mode {mode} instead of 100755 (run `git update-index --chmod=+x {path}` so Linux/macOS can execute it)."
            ));
        }
    }
}

fn collect_workspace_rust_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in [
        root.join("src"),
        root.join("tests"),
        root.join("crates"),
        root.join("preview").join("src"),
        root.join("xtask").join("src"),
    ] {
        rust_scan::collect_rs_recursive(&dir, &mut files);
    }
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::is_conventional_commit_title;

    #[test]
    fn validates_conventional_commit_titles() {
        assert!(is_conventional_commit_title("feat(ui): add headless dialog"));
        assert!(is_conventional_commit_title("fix!: handle empty dataset"));
        assert!(is_conventional_commit_title("chore(ci/win): enable cross-platform guardrails"));
        assert!(!is_conventional_commit_title("update stuff"));
        assert!(!is_conventional_commit_title("feat(UI): uppercase scope rejected"));
        assert!(!is_conventional_commit_title("feat:   "));
    }
}
