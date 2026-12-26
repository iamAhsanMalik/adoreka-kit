# Adoreka Kit Roadmap

This document tracks the architecture, milestones, and release plan for **Adoreka Kit** (`adoreka-kit`) — the unified UI, Charts, Data Grid, and Showcase ecosystem for **Dioxus `0.8`**.

## Architecture Principles

| Pillar | Standalone Crate(s) | Umbrella Feature | Status |
| --- | --- | --- | --- |
| **Charts & WorldMap** | `adoreka-charts-core`, `adoreka-charts` | `charts`, `charts-full` | **Live (`v0.1.0` on crates.io)** |
| **UI Components** | `adoreka-headless`, `adoreka-components` (synced with `dioxus-ui`) | `ui` | **In Progress** |
| **Data Grid** | `adoreka-grid` | `data-grid` | **Planned** |
| **Docs Shell** | `dx-docs-kit` (`iamAhsanMalik/docs-kit`) | `preview/` hub | **Live** |

## Milestones

### Phase 1 — Flagship Foundation & Umbrella `v0.1.0` (Current)
- [x] Publish `adoreka-charts-core` & `adoreka-charts` `v0.1.0` on crates.io.
- [x] Upgrade `dx-docs-kit` with `PackageSection` multi-package sidebar switcher, `kit-extensions.css` headless slot tokens, `PreviewWindow` toolbar (`DemoControlGroup`/`DemoControlButton`), and 1-frame sidebar collapse.
- [x] Scaffold `adoreka-kit` workspace with strict Rust lints (`forbid(unsafe_code)`, `deny(unwrap_used/expect_used/panic)`), `AGENTS.md` AI-agent guardrails, `deny.toml`, CI matrix, Dependabot, and reusable GitHub Pages workflow.
- [x] Ship modular `preview/` unified docs hub with 6 split Charts pages (max 1–3 live charts/page), Landing page, Overview, UI/Data-Grid placeholders, and Showcase page.
- [ ] Publish `adoreka-kit v0.1.0` to crates.io once Dioxus `0.8` stable releases.

### Phase 2 — UI Components Pillar (`v0.2.0`)
- [ ] Sync latest upstream Dioxus components into `iamAhsanMalik/dioxus-ui` and extract publishable `adoreka-headless` & `adoreka-components` crates.
- [ ] Wire `adoreka-kit` `ui` feature to published `adoreka-components` with zero CSS conflicts (`@layer`).
- [ ] Add modular UI documentation pages under `preview/src/pages/ui_*.rs` (Forms, Overlays, Navigation, Feedback, Data Display).
- [ ] Add Playwright E2E + Axe WCAG 2.1 AA verification for all UI + Charts pages in `adoreka-kit`.

### Phase 3 — High-Performance Data Grid (`v0.3.0`)
- [ ] Build pure-Rust virtualized grid core (`adoreka-grid-core`): sorting, multi-column filtering, grouping, column pinning, resizing, and RFC-4180 CSV export.
- [ ] Build headless Dioxus `0.8` compound primitives (`adoreka-grid`) supporting 100K+ rows at 60fps.
- [ ] Wire `adoreka-kit` `data-grid` feature and add modular Data Grid docs pages (`grid_basic.rs`, `grid_virtual.rs`, `grid_filtering.rs`).

### Phase 4 — Flagship Showcase & Dioxus `0.8` Stable (`v0.4.0`)
- [ ] Remove temporary `[patch.crates-io]` Dioxus alpha pins once Dioxus `0.8` stable ships.
- [ ] Ship full-stack reference templates in the Showcase pillar (Executive SaaS Analytics, Financial Trading Desk, Multi-Tenant POS Dashboard).
- [ ] Publish automated `llms.txt` + AI coding skill (`SKILL.md`) for one-shot `adoreka-kit` app scaffolding.
