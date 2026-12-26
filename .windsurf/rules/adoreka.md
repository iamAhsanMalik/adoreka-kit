# Windsurf Rules (`adoreka-kit`)

Follow [`AGENTS.md`](../../AGENTS.md) as the single source of truth.

- Headless-first features (`ui`, `charts`, `data-grid`) with opt-in `styled` / `*-styled`.
- Vertical-slice modules with composite component segregation and a 350-line file cap (or explicit `// ALLOW_LARGE_FILE: <reason>`).
- Zero `unsafe`, zero `.unwrap()`/`.expect()`/`panic!()`, zero `Box::leak`/`Vec::leak`, zero `document::eval`, zero `git` deps in root `Cargo.toml`.
- Run `cargo xtask pre-pr` (Windows, macOS, Linux) before every PR and use Conventional Commits.
