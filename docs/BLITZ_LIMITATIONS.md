# Dioxus Blitz (`dioxus-native`) Compatibility & Limitations Register

This living register documents every Dioxus Blitz (`dioxus-native`) limitation, CSS fallback, or target-conditional `wasm32` path across `adoreka-kit`. Every workaround added in any pillar MUST be recorded here with all four required fields:

1. **Limitation & Subsystem**
2. **Workaround**
3. **Affected Crate & File**
4. **Upgrade Trigger**

---

## Active Workarounds (Wave 1 — Charts & Unified Docs Hub)

| # | Limitation & Subsystem | Workaround | Affected Crate & File | Upgrade Trigger |
| --- | --- | --- | --- | --- |
| 1 | **CSS `backdrop-filter`** — Blitz / Stylo has partial or no GPU backdrop-blur compositing for floating overlays. | Provide a solid `--kit-popover-bg` / `--chart-surface-elevated` surface fallback first, then progressively enhance `backdrop-filter: blur(10px)` inside `@supports (backdrop-filter: blur(10px))`. Enforced automatically by `cargo xtask check` (`xtask/src/css_scan.rs`). | `preview/assets/adoreka-charts.css` | Remove `@supports` guard only after Blitz ships native `backdrop-filter` support verified by screenshot regression tests. |
| 2 | **CSS `color-mix()`** — Older Stylo / Blitz CSS parsers may reject or silently drop `color-mix(in srgb, ...)` declarations. | Declare a solid or `rgba(...)` `--kit-*` token fallback before the `@supports (color: color-mix(in srgb, white 50%, black))` block so badges, borders, and surfaces remain legible everywhere. Enforced by `cargo xtask check` (`xtask/src/css_scan.rs`). | `preview/assets/adoreka-charts.css`, `preview/assets/landing.css` | Revisit once Blitz's Stylo version supports CSS Color Level 4 `color-mix()` across desktop and mobile native targets. |
| 3 | **HTML5 `Canvas2D` Backend** — `web_sys::HtmlCanvasElement` and `CanvasRenderingContext2d` exist only on `wasm32-unknown-unknown` browsers; native Blitz / SSR targets have no browser 2D canvas DOM node. | When `renderer: RendererMode::Auto` (or `Canvas2D`) runs outside `wasm32`, `adoreka-charts` automatically compiles and renders the exact same pure-Rust `SceneIr` via crisp inline `<svg>` with zero `document::eval` and zero JS interop. | `adoreka-charts` (`crates/charts/adoreka-charts` in PR 1B; currently `adoreka-charts = "0.1.0"`) | Opt into native Vello / Skia surface rendering once `dioxus-native` exposes a stable, low-overhead canvas painter API. |
| 4 | **`WorldMap` `auto_rotate` Timer** — Continuous animation loops waste CPU/battery on native targets and require `requestAnimationFrame` / browser timers; continuous motion also violates WCAG 2.2.2 when enabled by default. | Default `auto_rotate` to `false` everywhere (enforced in `preview/src/pages/` by `xtask/src/a11y_scan.rs`), expose an explicit pause/play toggle, and gate browser rotation timers strictly behind `#[cfg(target_arch = "wasm32")]`. | `adoreka-charts` (`world_map`), `preview/src/pages/charts_world_map.rs` | Share a unified native/web frame tick hook once Dioxus `0.8` stable provides a cross-platform `request_animation_frame` primitive. |

---

## Logging Protocol for Future Waves

- **Wave 2 (Data Grid):** Log any Blitz workaround for `position: sticky` headers/pinned columns, scrollbar virtualization events, or clipboard export.
- **Wave 3 (UI & Platform Additions):** Log every typed `#[cfg(target_arch = "wasm32")] web_sys` path replacing legacy `document::eval` calls (focus traps, scroll lock, media players, clipboard, outside-click dismissal, theme sync).
