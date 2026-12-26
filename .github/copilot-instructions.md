Follow all Rust, Dioxus 0.8, headless-first architecture, vertical-slice component layout, and review standards defined in `AGENTS.md` at the repository root.

Non-negotiables:
- Never use `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, `Box::leak`, `Vec::leak`, or `document::eval`.
- Keep every `.rs` file <= 350 lines (or include `// ALLOW_LARGE_FILE: <reason>` within the top 10 lines); split composite components into dedicated submodules.
- Never add `git` dependencies to the publishable root `adoreka-kit` crate.
- Keep `preview/src/pages/*.rs` modular with at most 3 live charts/maps per page.
- Run `cargo xtask pre-pr` (cross-platform: Windows, macOS, Linux) before opening any pull request.
