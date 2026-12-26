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
- [ ] `cargo xtask pre-pr` passes locally (guardrails, `rustfmt`, feature matrix, WASM, Clippy, tests, docs, package hygiene)
- [ ] Zero `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, or `document::eval`
- [ ] Zero `.leak()` / `Box::leak` / `Vec::leak` calls in production code
- [ ] No `git` dependencies added to the root `adoreka-kit` crate
- [ ] Modular docs pages kept lightweight (max 1–3 live charts/maps per page)
- [ ] Any `#[allow/expect(clippy::...)]` includes a brief `//` rationale comment directly above it
- [ ] `cargo deny check advisories licenses bans sources` and MSRV (`1.96.1`) checks pass
