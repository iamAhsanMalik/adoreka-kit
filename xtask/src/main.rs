//! Cross-platform architecture guardrail and pre-PR verification runner for `adoreka-kit`.
//!
//! Runs identically on Windows (PowerShell / CMD / Git Bash), macOS, Linux, and CI with zero
//! external runtime dependencies (no Python, no GNU-specific shell tools).

mod a11y_scan;
mod component_scan;
mod css_scan;
mod guardrails;
mod headless_scan;
mod lexer;
mod manifest;
mod manifest_headless;
mod pre_pr;
mod rust_scan;
mod toml_lite;

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = match find_repo_root() {
        Ok(dir) => dir,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };

    match args.first().map(String::as_str) {
        Some("check") => run_check(&root),
        Some("pre-pr") => {
            let skip_deny = args.iter().any(|arg| arg == "--skip-deny");
            run_pre_pr(&root, skip_deny)
        }
        Some("check-pr-title") => {
            let title =
                args.get(1).cloned().or_else(|| env::var("PR_TITLE").ok()).unwrap_or_default();
            run_pr_title_check(&title)
        }
        Some("help" | "--help" | "-h") | None => {
            print_usage();
            if args.is_empty() { ExitCode::FAILURE } else { ExitCode::SUCCESS }
        }
        Some(other) => {
            eprintln!("error: unknown xtask subcommand `{other}`");
            print_usage();
            ExitCode::FAILURE
        }
    }
}

fn run_check(root: &Path) -> ExitCode {
    match guardrails::run_all(root) {
        Ok(report) => {
            println!(
                "OK: {} Rust files and all architecture/AI-agent guardrails passed.",
                report.rust_files_checked
            );
            for note in &report.notes {
                println!("  note: {note}");
            }
            ExitCode::SUCCESS
        }
        Err(errors) => {
            eprintln!("Architecture & AI-Agent Guardrails FAILED ({} issue(s)):", errors.len());
            for err in &errors {
                eprintln!("  - {err}");
            }
            ExitCode::FAILURE
        }
    }
}

fn run_pre_pr(root: &Path, skip_deny: bool) -> ExitCode {
    match pre_pr::run(root, skip_deny) {
        Ok(()) => {
            println!("ALL PRE-PR CHECKS PASSED.");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("PRE-PR CHECK FAILED: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_pr_title_check(title: &str) -> ExitCode {
    if guardrails::is_conventional_commit_title(title) {
        println!("OK: PR title follows Conventional Commits: {title}");
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "ERROR: PR title must follow Conventional Commits (e.g. 'feat(ui): add dialog'): {title:?}"
        );
        ExitCode::FAILURE
    }
}

fn find_repo_root() -> Result<PathBuf, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("unable to resolve workspace root from {}", manifest_dir.display()))
}

fn print_usage() {
    println!("Usage: cargo xtask <command>");
    println!();
    println!("Commands:");
    println!("  check                  Run architecture, line-ending, and AI-agent guardrails");
    println!("  pre-pr [--skip-deny]   Run the full cross-platform pre-PR verification gate");
    println!("  check-pr-title [TITLE] Validate a Conventional Commits PR title (or $PR_TITLE)");
}
