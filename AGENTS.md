# AI Agent & Engineering Standards (`adoreka-kit`)

This file is the **single canonical source of truth** for every human contributor and AI coding agent (Claude Code, Cursor, GitHub Copilot, Gemini CLI, Windsurf, Codex, OpenCode, Zed). CI enforces these rules automatically before merge.

## 1. Headless-First & Vertical-Slice Architecture

1. **100% Pure-Headless Library Contract (Demo Styling in `preview/` Only):**
   - Publishable library crates (`adoreka-kit`, `adoreka-headless`, `adoreka-charts`, `adoreka-charts-core`, `adoreka-grid`, `adoreka-grid-core`, `adoreka-attributes`) are **100% pure headless** — zero CSS files, zero theme assets, zero `styled` features.
   - Reference/demo stylesheets (`preview/assets/adoreka-*.css`) and the internal theme crate (`adoreka-components`, `publish = false`) live strictly for `preview/` and visual/Axe testing; `xtask` blocks any publishable crate from shipping `.css` files or declaring `styled*` features.
   - Root `adoreka-kit` uses `default = []` so consumers opt into only the exact pillars and fine-grained modules they need (`ui-core`, `ui-forms`, `ui-data`, `ui-media`, `ui-sound`, `ui-enterprise`, `charts-*`, `data-grid`, `data-grid-serde`).
2. **Canonical Directory Layout:**
   - In this umbrella crate (`adoreka-kit`), every pillar lives in its own module directory (`src/charts/mod.rs`, `src/ui/mod.rs`, `src/data_grid/mod.rs`, `src/styled/mod.rs`). Never dump pillar code into `src/lib.rs`.
   - In standalone component crates (`adoreka-headless`, `adoreka-components`, `adoreka-charts`, `adoreka-grid`), every component/feature MUST be an independent **vertical slice** (`src/<slice>/{mod.rs, context.rs, root.rs, trigger.rs, content.rs, tests.rs}`).
   - **Composite Component Segregation:** Never cram unrelated components or all composite parts into a single monolithic file. Split `Root`, `Trigger`, `Header`, `Content`, `Canvas`, `Tooltip`, etc. into dedicated submodules.
   - **Zero Cross-Slice Private Coupling:** A slice may import only from shared `core/` utilities — never private internals of sibling slices.
3. **350-Line Hard File Cap:**
   - Every `.rs` file in `src/`, `crates/`, `preview/src/`, and `xtask/src/` MUST stay **≤ 350 lines**.
   - If a file genuinely requires more lines (e.g. geometry/math tables), you MUST add a top-level comment within the first 10 lines: `// ALLOW_LARGE_FILE: <specific technical reason>`. Without this justification, `cargo xtask check` (and CI) will fail — split the file into composite submodules instead.

## 2. Non-Negotiable Rust Standards

1. **Zero `unsafe`:** `#![forbid(unsafe_code)]` is enabled workspace-wide.
2. **Zero Panics & Zero Leaks in Production Code:** Enforced by `[workspace.lints.clippy]` and `clippy.toml`:
   - `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro` are `deny`.
   - `disallowed-methods` bans `Box::leak` and `Vec::leak`; `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, and `dbg_macro` are `deny` in production and allowed in unit/integration tests via `clippy.toml`.
   - Complexity caps: `cognitive-complexity-threshold = 15`, `too-many-lines-threshold = 120`, `type-complexity-threshold = 250`, `too-many-arguments-threshold = 10`.
3. **Strict Formatting (`rustfmt.toml`):**
   - Edition `2024`, `max_width = 100`, `newline_style = "Unix"`, `use_small_heuristics = "Max"`, `merge_derives = false`, `use_field_init_shorthand = true`, `use_try_shorthand = true`, `reorder_imports = true`, `reorder_modules = true`.
   - Enforced identically on stable Rust locally (`cargo xtask pre-pr`) and in CI across Windows, macOS, and Linux via `cargo fmt --all -- --check`.
   - `.gitattributes` enforces Unix `LF` line endings across all OSes so Windows checkouts stay 100% compatible with `rustfmt` and `.githooks/*`.
4. **Strict Rustdoc:** `#![warn(missing_docs)]` and `RUSTDOCFLAGS="-Dwarnings" cargo doc -p adoreka-kit --no-deps --all-features`.
5. **Crates.io Publishability & Supply Chain (`deny.toml`):**
   - Root `adoreka-kit` `[dependencies]` MUST NEVER contain `git = "..."` dependencies.
   - `cargo-deny` enforces `yanked = "deny"`, `unmaintained = "workspace"`, `wildcards = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, and bans `openssl-sys` (except via `native-tls`/`openssl` wrappers) and `tauri`.
6. **Zero `document::eval`:** Never use `document::eval`. Use typed `web-sys` APIs gated behind `#[cfg(target_arch = "wasm32")]`.
7. **Clippy Suppression Policy:** Every `#[allow(clippy::...)]` or `#[expect(clippy::...)]` MUST have a single-line `//` justification comment immediately above it. Blanket suppressions (`allow(warnings)`, `allow(clippy::all)`, `allow(clippy::pedantic)`, `allow(clippy::unwrap_used)`, `allow(clippy::expect_used)`, `allow(clippy::panic)`, `allow(unsafe_code)`, `allow(missing_docs)`) are forbidden.

## 3. Accessibility (WAI-ARIA & WCAG 2.2 AA)

1. **Static A11y Guardrails (`cargo xtask check`):**
   - Never set positive `tabindex` (`> 0`) — use `0` or `-1` only (WCAG 2.4.3).
   - Every `img { ... }` element MUST include an `alt:` attribute (`alt: ""` for decorative images; WCAG 1.1.1).
   - Library components (`src/`, `crates/`) MUST NOT attach `onclick:` to `<div>` or `<span>` without both `role:` and a keyboard handler (`onkeydown:`/`onkeyup:`); prefer native `<button>` (WCAG 2.1.1).
   - Never remove focus outlines (`outline: none` / `outline: 0`) without defining a `:focus-visible` indicator (WCAG 2.4.7).
   - Any stylesheet defining `@keyframes` or `animation:` MUST include `@media (prefers-reduced-motion: reduce)` handling (WCAG 2.3.3).
   - `WorldMap` demos MUST default to `auto_rotate: false` with an explicit user control (WCAG 2.2.2).
2. **Runtime E2E & Axe-Core Parity (Playwright):**
   - Preserve 100% of upstream `DioxusLabs/components` Playwright keyboard, focus-trap, roving-tabindex, and ARIA specs.
   - Every interactive UI component, chart, and data grid demo MUST pass `@axe-core/playwright` WCAG 2.2 AA scans with **0 violations** in both **Dark** and **Light** themes (100% component coverage — no sampling).

## 4. Documentation Hub (`preview/`) Standards

1. **Use `dx-docs-kit` Natively:** Never override `@layer dx-kit.*` or `@scope` isolation rules.
2. **Base UI–Style Headless vs. Styled Previews:** Component doc pages should use `PreviewWindow`'s `toolbar` (`DemoControlGroup` / `DemoControlButton`) to toggle between raw `Headless` behavior and opt-in `Styled` presentation.
3. **Modular Page Splitting (Anti-Lag Rule):** Keep every doc page in its own module under `preview/src/pages/` with **at most 3 live charts or maps per page**.

## 5. Mandatory Pre-PR Gate & Commit Hygiene

- **Before pushing or opening any PR**, run `cargo xtask pre-pr` (works natively on Windows PowerShell/CMD, macOS, and Linux with zero Python/Bash requirements; thin wrappers `./scripts/pre-pr.sh` and `./scripts/pre-pr.ps1` are also provided, or enable the git hook once via `git config core.hooksPath .githooks`).
- **Focused Commits & PRs:** Use Conventional Commits (`feat(ui): ...`, `fix(charts): ...`, `chore(ci): ...`). Keep each PR scoped to a single pillar or concern — never bundle unrelated refactors or giant multi-pillar dumps.
- **Multi-Agent Review Loop (Builder → Critic → Verifier):** Build minimal scoped changes → audit for BLOCKER/MAJOR architecture or lint violations → run `cargo xtask pre-pr` and verify CI is 100% green before merging.
