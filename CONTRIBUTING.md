# Contributing to Adoreka Kit

Thank you for contributing to `adoreka-kit`. Please read [`AGENTS.md`](AGENTS.md) before opening a pull request — it defines the exact Rust, Dioxus `0.8`, and review standards enforced in CI.

## Prerequisites

- **Rust:** `1.96.1` or newer (Edition `2024`)
- **WASM target:** `rustup target add wasm32-unknown-unknown`
- **Dioxus CLI** (for `preview/`): `dioxus-cli 0.7.9`
- **Optional (enforced in CI):** `cargo install --locked cargo-deny`

## Enable Automatic Pre-Push Hook (Once per Clone)

```bash
git config core.hooksPath .githooks
```

## Verification Gate (Windows, macOS & Linux)

Run the single cross-platform pre-PR gate before pushing (identical to CI):

```bash
cargo xtask pre-pr
```

Platform wrappers are also available if you prefer them:

- **macOS / Linux / Git Bash:** `./scripts/pre-pr.sh`
- **Windows PowerShell:** `./scripts/pre-pr.ps1`
- **Architecture & AI guardrails only:** `cargo xtask check`
