# Contributing to Adoreka Kit

Thank you for contributing to `adoreka-kit`. Please read [`AGENTS.md`](AGENTS.md) before opening a pull request — it defines the exact Rust, Dioxus `0.8`, and review standards enforced in CI.

## Prerequisites

- **Rust:** `1.96.1` or newer (Edition `2024`)
- **WASM target:** `rustup target add wasm32-unknown-unknown`
- **Dioxus CLI** (for `preview/`): `dioxus-cli 0.7.9`

## Verification Checklist

Run every command below before pushing:

```bash
cargo fmt --all -- --check
cargo check --no-default-features
cargo check --all-features
cargo check -p adoreka-kit --target wasm32-unknown-unknown --all-features
cargo check -p preview --target wasm32-unknown-unknown
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-Dwarnings" cargo doc --no-deps --all-features
```
