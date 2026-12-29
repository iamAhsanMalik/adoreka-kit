<div align="center">

# Adoreka Kit — Unified UI, Charts & Data Grid Toolkit for Dioxus

**One feature-gated crate and unified documentation hub for building production Dioxus `0.8` applications in pure Rust.**

[![MSRV](https://img.shields.io/badge/rustc-1.96.1+-orange.svg?style=flat-square)](Cargo.toml)
[![Dioxus 0.8](https://img.shields.io/badge/Dioxus-0.8-0ea5e9?style=flat-square)](https://dioxuslabs.com/)
[![Zero unsafe](https://img.shields.io/badge/unsafe-forbid-10b981?style=flat-square)](AGENTS.md)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=flat-square)](#license)
[![CI](https://github.com/iamAhsanMalik/adoreka-kit/actions/workflows/ci.yml/badge.svg)](https://github.com/iamAhsanMalik/adoreka-kit/actions/workflows/ci.yml)

[Live Docs Hub](https://iamahsanmalik.github.io/adoreka-kit/) &nbsp;·&nbsp;
[Roadmap](ROADMAP.md) &nbsp;·&nbsp;
[AI & Rust Standards](AGENTS.md) &nbsp;·&nbsp;
[llms.txt](llms.txt) &nbsp;·&nbsp;
[Contributing](CONTRIBUTING.md) &nbsp;·&nbsp;
[Security](SECURITY.md)

</div>

## Why Adoreka Kit?

Instead of wiring disconnected UI, charting, mapping, and table crates by hand, **Adoreka Kit** gives you a single, feature-gated umbrella crate (`adoreka-kit`) backed by focused, independently publishable standalone crates:

| Pillar | Feature Flags (`default = []`) | Backing Crate | Status |
| --- | --- | --- | --- |
| **Charts & 3D WorldMap** | `charts-cartesian`, `charts-polar`, `charts-candlestick`, `charts-canvas`, `charts-world-map`, `charts-serde`, `charts`, `charts-full` | `adoreka-charts-core`, [`adoreka-charts`](https://crates.io/crates/adoreka-charts) | Live |
| **UI Primitives (106)** | `ui-core`, `ui-forms`, `ui-data`, `ui-media`, `ui-sound`, `ui-enterprise`, `ui`, `ui-full` | `adoreka-attributes`, `adoreka-headless` | Live |
| **Data Grid** | `data-grid`, `data-grid-serde`, `data-grid-full` | `adoreka-grid-core`, `adoreka-grid` | Live |
| **All Headless Pillars** | `full` *(0 bytes CSS)* | All publishable library crates | Live |

## Installation

> **Pre-release notice:** `adoreka-kit` `0.1.0` is not yet published on crates.io. Consume it directly from Git while Dioxus `0.8` is in alpha:

```toml
[dependencies]
dioxus = { version = "=0.8.0-alpha.4", features = ["web"] }
adoreka-kit = { git = "https://github.com/iamAhsanMalik/adoreka-kit", default-features = false, features = ["ui-core", "data-grid", "charts-cartesian"] }
```

Every publishable crate is **100% pure headless** (zero CSS, zero theme assets) so it composes cleanly with Tailwind CSS, custom CSS, or any separate design system. Demo stylesheets live strictly under `preview/` (`publish = false`).

## Quick Start

```rust
use dioxus::prelude::*;
use adoreka_kit::prelude::*;

#[component]
fn RevenueCard() -> Element {
    let series = vec![ChartSeries::new(
        "MRR",
        vec![
            DataPoint::new("Jan", 120.0),
            DataPoint::new("Feb", 185.0),
            DataPoint::new("Mar", 240.0),
        ],
    )];

    rsx! {
        chart::Root {
            kind: ChartKind::Area,
            renderer: RendererMode::Auto,
            series,
            chart::Header {
                chart::Title { "Monthly Recurring Revenue" }
                chart::Legend {}
            }
            chart::Canvas {}
            chart::Tooltip {}
        }
    }
}
```

## Engineering & Review Standards

This repository enforces flagship Rust quality from day one for both humans and AI agents (see [`AGENTS.md`](AGENTS.md)):

- `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, `expect_used = "deny"`, `panic = "deny"`, and `clippy::pedantic` with `-D warnings`.
- Zero `document::eval` and zero `git` dependencies in the publishable root `adoreka-kit` crate.
- Strict modular documentation pages under `preview/src/pages/` (max 1–3 live charts/maps per page for 60fps interaction).
- Automated CI checks for formatting, Clippy, feature matrix, `wasm32-unknown-unknown`, tests, rustdoc, `cargo-deny`, and AI-agent guardrails.

## Local Development

```bash
# Run full cross-platform quality gate (Windows, macOS, Linux — exact CI parity)
cargo xtask pre-pr

# Enable automatic pre-push hook once per clone
git config core.hooksPath .githooks

# Run the unified docs hub locally
cd preview && dx serve --web
```

## Contributing & Security

- Roadmap & milestones: [`ROADMAP.md`](ROADMAP.md)
- AI-agent & Rust quality contract: [`AGENTS.md`](AGENTS.md)
- Contribution guide: [`CONTRIBUTING.md`](CONTRIBUTING.md)
- Community standards: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
- Vulnerability reporting: [`SECURITY.md`](SECURITY.md)

## License

Dual-licensed under either of:

- **MIT License** ([`LICENSE-MIT`](LICENSE-MIT))
- **Apache License, Version 2.0** ([`LICENSE-APACHE`](LICENSE-APACHE))

at your option.
