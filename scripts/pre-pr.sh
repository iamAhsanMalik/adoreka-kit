#!/usr/bin/env bash
set -euo pipefail

echo "==> [1/7] Architecture & AI-Agent Guardrails"
bash scripts/check_architecture.sh

echo "==> [2/7] Rust Formatting"
if rustup toolchain list | grep -q "^nightly"; then
  cargo +nightly fmt --all -- --check \
    --config unstable_features=true,group_imports=StdExternalCrate,imports_granularity=Module,format_code_in_doc_comments=true
else
  cargo fmt --all -- --check
fi

echo "==> [3/7] Feature Matrix (Headless-First, Fine-Grained & Opt-In Styled)"
cargo check -p adoreka-kit --no-default-features
cargo check -p adoreka-kit --no-default-features --features charts-cartesian
cargo check -p adoreka-kit --no-default-features --features charts-polar
cargo check -p adoreka-kit --no-default-features --features charts-candlestick
cargo check -p adoreka-kit --no-default-features --features charts-world-map
cargo check -p adoreka-kit --no-default-features --features ui
cargo check -p adoreka-kit --no-default-features --features data-grid
cargo check -p adoreka-kit --no-default-features --features charts
cargo check -p adoreka-kit --features charts-full
cargo check -p adoreka-kit --features styled
cargo check -p adoreka-kit --features ui-styled
cargo check -p adoreka-kit --features charts-styled
cargo check -p adoreka-kit --features data-grid-styled
cargo check -p adoreka-kit --all-features

echo "==> [4/7] WASM Target Checks"
cargo check -p adoreka-kit --target wasm32-unknown-unknown --all-features
cargo check -p preview --target wasm32-unknown-unknown

echo "==> [5/7] Clippy (-D warnings)"
cargo clippy --workspace --all-targets --all-features -- -D warnings

echo "==> [6/7] Unit & Doc Tests + Rustdoc"
cargo test --workspace --all-features
RUSTDOCFLAGS="-Dwarnings" cargo doc -p adoreka-kit --no-deps --all-features

echo "==> [7/7] Supply Chain (cargo-deny)"
if command -v cargo-deny >/dev/null 2>&1; then
  cargo deny --workspace --all-features check advisories licenses bans sources
else
  echo "WARN: cargo-deny not installed locally (enforced in CI)."
fi

echo "ALL PRE-PR CHECKS PASSED."
