# AI Agent & Engineering Standards (`adoreka-kit`)

This file is the **single canonical source of truth** for every human contributor and AI coding agent (Claude Code, Cursor, GitHub Copilot, Gemini CLI, Windsurf, Codex, OpenCode, Zed). CI enforces these rules automatically before merge.

## 1. Headless-First & Vertical-Slice Architecture

1. **Headless-First Feature Contract (Opt-In Styling):**
   - Base pillar features (`ui`, `charts`, `data-grid`, `charts-full`) are **headless-first** — zero CSS, zero theme assets, zero styling opinions.
   - Design-system styling is strictly opt-in via `styled` (or per-pillar `ui-styled`, `charts-styled`, `data-grid-styled`) using layered CSS (`@layer adoreka.tokens, adoreka.components`).
   - Headless builds (`cargo check --no-default-features --features ui`) MUST compile with zero CSS/theme crate overhead.
2. **Canonical Directory Layout:**
   - In this umbrella crate (`adoreka-kit`), every pillar lives in its own module directory (`src/charts/mod.rs`, `src/ui/mod.rs`, `src/data_grid/mod.rs`, `src/styled/mod.rs`). Never dump pillar code into `src/lib.rs`.
   - In standalone component crates (`adoreka-headless`, `adoreka-components`, `adoreka-charts`, `adoreka-grid`), every component/feature MUST be an independent **vertical slice** (`src/<slice>/{mod.rs, context.rs, root.rs, trigger.rs, content.rs, tests.rs}`).
   - **Composite Component Segregation:** Never cram unrelated components or all composite parts into a single monolithic file. Split `Root`, `Trigger`, `Header`, `Content`, `Canvas`, `Tooltip`, etc. into dedicated submodules.
   - **Zero Cross-Slice Private Coupling:** A slice may import only from shared `core/` utilities — never private internals of sibling slices.
3. **350-Line Hard File Cap:**
   - Every `.rs` file in `src/` and `preview/src/` MUST stay **≤ 350 lines**.
   - If a file genuinely requires more lines (e.g. geometry/math tables), you MUST add a top-level comment within the first 10 lines: `// ALLOW_LARGE_FILE: <specific technical reason>`. Without this justification, `scripts/check_architecture.sh` and CI will fail — split the file into composite submodules instead.

## 2. Non-Negotiable Rust Standards

1. **Zero `unsafe`:** `#![forbid(unsafe_code)]` is enabled workspace-wide.
2. **Zero Panics & Zero Leaks in Production Code:** Enforced by `[workspace.lints.clippy]` and `clippy.toml`:
   - `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro` are `deny`.
   - `disallowed-methods` bans `Result::unwrap`, `Option::unwrap`, `Result::expect`, `Option::expect`, `Box::leak`, and `Vec::leak` (allowed in unit tests only).
   - Complexity caps: `cognitive-complexity-threshold = 15`, `too-many-lines-threshold = 120`, `type-complexity-threshold = 250`, `too-many-arguments-threshold = 10`.
3. **Strict Formatting (`rustfmt.toml`):**
   - Edition `2024`, `max_width = 100`, `use_small_heuristics = "Max"`, `merge_derives = false`, `group_imports = "StdExternalCrate"`, `imports_granularity = "Module"`, `format_code_in_doc_comments = true`.
   - Enforced in CI via `cargo +nightly fmt --all -- --check --config unstable_features=true`.
4. **Strict Rustdoc:** `#![warn(missing_docs)]` and `RUSTDOCFLAGS="-Dwarnings" cargo doc -p adoreka-kit --no-deps --all-features`.
5. **Crates.io Publishability & Supply Chain (`deny.toml`):**
   - Root `adoreka-kit` `[dependencies]` MUST NEVER contain `git = "..."` dependencies.
   - `cargo-deny` enforces `yanked = "deny"`, `unmaintained = "workspace"`, `wildcards = "deny"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, and bans `openssl-sys` (except via `native-tls`/`openssl` wrappers) and `tauri`.
6. **Zero `document::eval`:** Never use `document::eval`. Use typed `web-sys` APIs gated behind `#[cfg(target_arch = "wasm32")]`.
7. **Clippy Suppression Policy:** Every `#[allow(clippy::...)]` MUST have a single-line `//` justification comment immediately above it.

## 3. Documentation Hub (`preview/`) Standards

1. **Use `dx-docs-kit` Natively:** Never override `@layer dx-kit.*` or `@scope` isolation rules.
2. **Base UI–Style Headless vs. Styled Previews:** Component doc pages should use `PreviewWindow`'s `toolbar` (`DemoControlGroup` / `DemoControlButton`) to toggle between raw `Headless` behavior and opt-in `Styled` presentation.
3. **Modular Page Splitting (Anti-Lag Rule):** Keep every doc page in its own module under `preview/src/pages/` with **at most 3 live charts or maps per page**.

## 4. Mandatory Pre-PR Gate & Commit Hygiene

- **Before pushing or opening any PR**, run `./scripts/pre-pr.sh` (or enable the git hook once via `git config core.hooksPath .githooks`).
- **Focused Commits & PRs:** Use Conventional Commits (`feat(ui): ...`, `fix(charts): ...`, `chore(ci): ...`). Keep each PR scoped to a single pillar or concern — never bundle unrelated refactors or giant multi-pillar dumps.
- **Multi-Agent Review Loop (Builder → Critic → Verifier):** Build minimal scoped changes → audit for BLOCKER/MAJOR architecture or lint violations → run `./scripts/pre-pr.sh` and verify CI is 100% green before merging.
