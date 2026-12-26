## Summary
<!-- Describe what changed and why. -->

## Pillar(s) Affected
- [ ] Umbrella crate (`adoreka-kit`)
- [ ] Charts (`charts` / `charts-full`)
- [ ] UI (`ui`)
- [ ] Data Grid (`data-grid`)
- [ ] Docs Hub (`preview/`)
- [ ] CI / Governance / Docs

## Quality & AI-Agent Guardrail Checklist (`AGENTS.md`)
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings` passes
- [ ] `cargo check --no-default-features` and `wasm32-unknown-unknown` pass
- [ ] Zero `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, or `document::eval`
- [ ] Zero `.leak()` / `Box::leak` calls inside Dioxus component render paths
- [ ] No `git` dependencies added to the root `adoreka-kit` crate
- [ ] Modular docs pages kept lightweight (max 1–3 live charts/maps per page)
- [ ] Any `#[allow(clippy::...)]` includes a brief justification comment
- [ ] `cargo deny check advisories licenses bans sources` and MSRV (`1.96.1`) checks pass
