//! Cross-platform pre-PR verification gate with exact CI parity.

use std::env;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::guardrails;

const FEATURE_MATRIX: &[&[&str]] = &[
    &["--no-default-features"],
    &["--no-default-features", "--features", "charts-cartesian"],
    &["--no-default-features", "--features", "charts-polar"],
    &["--no-default-features", "--features", "charts-candlestick"],
    &["--no-default-features", "--features", "charts-canvas"],
    &["--no-default-features", "--features", "charts-world-map"],
    &["--no-default-features", "--features", "charts-serde"],
    &["--no-default-features", "--features", "charts"],
    &["--no-default-features", "--features", "charts-full"],
    &["--no-default-features", "--features", "ui-core"],
    &["--no-default-features", "--features", "ui-forms"],
    &["--no-default-features", "--features", "ui-data"],
    &["--no-default-features", "--features", "ui-media"],
    &["--no-default-features", "--features", "ui-sound"],
    &["--no-default-features", "--features", "ui-enterprise"],
    &["--no-default-features", "--features", "ui"],
    &["--no-default-features", "--features", "ui-full"],
    &["--no-default-features", "--features", "data-grid"],
    &["--no-default-features", "--features", "data-grid-serde"],
    &["--no-default-features", "--features", "data-grid-full"],
    &["--no-default-features", "--features", "full"],
    &["--all-features"],
];

const STANDALONE_CRATES: &[&str] = &[
    "adoreka-charts-core",
    "adoreka-charts",
    "adoreka-grid-core",
    "adoreka-grid",
    "adoreka-attributes",
    "adoreka-headless",
    "adoreka-components",
];

const FORBIDDEN_PACKAGE_PREFIXES: &[&str] = &[
    ".agents/",
    ".cursor/",
    ".githooks/",
    ".github/",
    ".windsurf/",
    "crates/",
    "docs/",
    "scripts/",
    "xtask/",
    "AGENTS.md",
    "CLAUDE.md",
    "GEMINI.md",
    "robots.txt",
    "sitemap.xml",
];

/// Runs the complete 8-step pre-PR quality gate.
pub fn run(root: &Path, skip_deny: bool) -> Result<(), String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());

    println!("==> [1/8] Architecture & AI-Agent Guardrails");
    match guardrails::run_all(root) {
        Ok(report) => {
            println!(
                "OK: {} Rust files and all architecture/AI-agent guardrails passed.",
                report.rust_files_checked
            );
            for note in &report.notes {
                println!("  note: {note}");
            }
        }
        Err(errors) => {
            for err in &errors {
                eprintln!("  - {err}");
            }
            return Err(format!("{} guardrail check(s) failed", errors.len()));
        }
    }

    println!("==> [2/8] Rust Formatting (strict rustfmt.toml)");
    run_cmd(root, &cargo, &["fmt", "--all", "--", "--check"], &[])?;

    println!("==> [3/8] Feature Matrix (Headless-First, Fine-Grained & Opt-In Styled)");
    for flags in FEATURE_MATRIX {
        let mut args = vec!["check", "-p", "adoreka-kit"];
        args.extend_from_slice(flags);
        run_cmd(root, &cargo, &args, &[])?;
    }
    for krate in STANDALONE_CRATES {
        run_cmd(root, &cargo, &["check", "-p", krate, "--no-default-features"], &[])?;
        run_cmd(root, &cargo, &["check", "-p", krate, "--all-features"], &[])?;
    }

    println!("==> [4/8] WASM Target Checks");
    ensure_wasm_target_installed(root)?;
    run_cmd(
        root,
        &cargo,
        &[
            "check",
            "--workspace",
            "--exclude",
            "xtask",
            "--target",
            "wasm32-unknown-unknown",
            "--all-features",
        ],
        &[],
    )?;

    println!("==> [5/8] Clippy (-D warnings)");
    run_cmd(
        root,
        &cargo,
        &["clippy", "--workspace", "--all-targets", "--all-features", "--", "-D", "warnings"],
        &[],
    )?;

    println!("==> [6/8] Unit & Doc Tests + Rustdoc (-D warnings)");
    run_cmd(root, &cargo, &["test", "--workspace", "--all-features"], &[])?;
    run_cmd(
        root,
        &cargo,
        &[
            "doc",
            "--workspace",
            "--exclude",
            "preview",
            "--exclude",
            "xtask",
            "--no-deps",
            "--all-features",
        ],
        &[("RUSTDOCFLAGS", "-Dwarnings")],
    )?;

    println!("==> [7/8] Publishable Crate Package Hygiene");
    check_package_list(root, &cargo)?;

    println!("==> [8/8] Supply Chain (cargo-deny)");
    if skip_deny {
        println!("SKIP: --skip-deny passed (cargo-deny runs in dedicated CI job).");
    } else if has_cargo_deny(root, &cargo) {
        run_cmd(
            root,
            &cargo,
            &[
                "deny",
                "--workspace",
                "--all-features",
                "check",
                "advisories",
                "licenses",
                "bans",
                "sources",
            ],
            &[],
        )?;
    } else {
        println!(
            "WARN: cargo-deny is not installed locally (enforced in CI; install via `cargo install --locked cargo-deny`)."
        );
    }

    Ok(())
}

fn ensure_wasm_target_installed(root: &Path) -> Result<(), String> {
    let output = Command::new("rustup")
        .args(["target", "list", "--installed"])
        .current_dir(root)
        .output()
        .map_err(|err| format!("failed to execute `rustup target list --installed`: {err}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("`rustup target list --installed` failed: {stderr}"));
    }
    let list = String::from_utf8_lossy(&output.stdout);
    if list.lines().any(|line| line.trim() == "wasm32-unknown-unknown") {
        Ok(())
    } else {
        Err("wasm32-unknown-unknown target is not installed. Run `rustup target add wasm32-unknown-unknown`.".to_string())
    }
}

fn check_package_list(root: &Path, cargo: &str) -> Result<(), String> {
    let output = Command::new(cargo)
        .args(["package", "--list", "-p", "adoreka-kit", "--allow-dirty"])
        .current_dir(root)
        .output()
        .map_err(|err| format!("failed to run cargo package --list: {err}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("cargo package --list failed: {stderr}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut leaked = Vec::new();
    for line in stdout.lines() {
        let normalized = line.trim().replace('\\', "/");
        if FORBIDDEN_PACKAGE_PREFIXES
            .iter()
            .any(|prefix| normalized == *prefix || normalized.starts_with(prefix))
        {
            leaked.push(normalized);
        }
    }

    if leaked.is_empty() {
        println!("OK: publishable adoreka-kit package list is clean.");
        Ok(())
    } else {
        Err(format!(
            "publishable adoreka-kit tarball includes repo-only files: {}",
            leaked.join(", ")
        ))
    }
}

fn has_cargo_deny(root: &Path, cargo: &str) -> bool {
    Command::new(cargo)
        .args(["deny", "--version"])
        .current_dir(root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

fn run_cmd(root: &Path, program: &str, args: &[&str], envs: &[(&str, &str)]) -> Result<(), String> {
    let mut cmd = Command::new(program);
    cmd.args(args).current_dir(root);
    for &(key, val) in envs {
        cmd.env(key, val);
    }
    let status = cmd
        .status()
        .map_err(|err| format!("failed to execute `{program} {}`: {err}", args.join(" ")))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("command `{program} {}` exited with status {status}", args.join(" ")))
    }
}

#[cfg(test)]
mod tests {
    use super::{FORBIDDEN_PACKAGE_PREFIXES, STANDALONE_CRATES};

    #[test]
    fn standalone_crates_cover_all_workspace_library_crates() {
        assert_eq!(STANDALONE_CRATES.len(), 7);
        for expected in [
            "adoreka-charts-core",
            "adoreka-charts",
            "adoreka-grid-core",
            "adoreka-grid",
            "adoreka-attributes",
            "adoreka-headless",
            "adoreka-components",
        ] {
            assert!(STANDALONE_CRATES.contains(&expected));
        }
    }

    #[test]
    fn forbidden_package_prefixes_block_repo_only_paths() {
        for blocked in ["crates/", "xtask/", ".github/", "AGENTS.md", "scripts/"] {
            assert!(FORBIDDEN_PACKAGE_PREFIXES.contains(&blocked));
        }
    }
}
