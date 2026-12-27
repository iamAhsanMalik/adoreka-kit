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
| 3 | **HTML5 `Canvas2D` Backend** — `web_sys::HtmlCanvasElement` and `CanvasRenderingContext2d` exist only on `wasm32-unknown-unknown` browsers; native Blitz / SSR targets have no browser 2D canvas DOM node. | When `renderer: RendererMode::Auto` (or `Canvas2D`) runs outside `wasm32`, `adoreka-charts` automatically compiles and renders the exact same pure-Rust `SceneIr` via crisp inline `<svg>` with zero `document::eval` and zero JS interop. | `crates/charts/adoreka-charts/src/chart/canvas2d.rs` | Opt into native Vello / Skia surface rendering once `dioxus-native` exposes a stable, low-overhead canvas painter API. |
| 4 | **`WorldMap` `auto_rotate` Timer** — Continuous animation loops waste CPU/battery on native targets and require `requestAnimationFrame` / browser timers; continuous motion also violates WCAG 2.2.2 when enabled by default. | Default `auto_rotate` to `false` everywhere (enforced in `preview/src/pages/` by `xtask/src/a11y_scan.rs`), expose an explicit pause/play toggle, and gate browser rotation timers strictly behind `#[cfg(target_arch = "wasm32")]`. | `crates/charts/adoreka-charts/src/world_map/root.rs`, `preview/src/pages/charts_world_map.rs` | Share a unified native/web frame tick hook once Dioxus `0.8` stable provides a cross-platform `request_animation_frame` primitive. |

---

## Active Workarounds (Wave 2 — Data Grid)

| # | Limitation & Subsystem | Workaround | Affected Crate & File | Upgrade Trigger |
| --- | --- | --- | --- | --- |
| 5 | **CSS `position: sticky` on Table Cells/Headers** — Blitz / Stylo table layout engines have inconsistent sticky-cell compositing inside scrolling `overflow-x: auto` wrappers. | Default pinned headers and cells to `position: relative` with solid `--grid-bg` / `--grid-surface-subtle` backgrounds, then progressively enable `position: sticky` inside `@supports (position: sticky)`. | `crates/grid/adoreka-grid/assets/adoreka-grid.css` | Remove `@supports` guard once Blitz verifies sticky `th`/`td` positioning inside scrollable table viewports. |
| 6 | **Browser-Only Storage, DOM Focus & Blob Downloads** — `window.localStorage`, `HtmlElement::focus()`, and `Blob` / `<a download>` CSV exports exist only on `wasm32` browsers; SSR and native Blitz lack Web DOM APIs. | Gate all three paths strictly behind `#[cfg(target_arch = "wasm32")]` using typed `web_sys` APIs (zero `document::eval`), with clean no-op stubs on non-WASM targets so native/SSR builds compile and run cleanly. | `crates/grid/adoreka-grid/src/dom.rs` | Replace stubs with native `dioxus-desktop` / `dioxus-native` file-save dialog and persistence hooks once stabilized. |

---

## Active Workarounds (Wave 3 — Headless UI Primitives)

| # | Limitation & Subsystem | Workaround | Affected Crate & File | Upgrade Trigger |
| --- | --- | --- | --- | --- |
| 7 | **Browser-Only Focus Traps, Outside-Click Dismissal, Scroll Lock & Global Listeners** — Legacy `dioxus_document::eval` JS bridges fail in strict zero-eval builds and native Blitz / SSR targets lack Web DOM APIs (`window`, `document`, `addEventListener`, `HtmlElement::focus`, `visualViewport`). | Replace every `dioxus_document::eval` call with typed `#[cfg(target_arch = "wasm32")]` `web_sys` RAII guards (`EventListenerGuard`, `ListenerGroup`, `FocusTrapGuard`) that detach listeners and restore focus on `Drop`, paired with zero-cost no-op stubs on non-WASM targets. | `crates/ui/adoreka-headless/src/core/dom_web.rs`, `crates/ui/adoreka-headless/src/core/dom_stub.rs` | Replace non-WASM stubs with native `dioxus-native` / `dioxus-desktop` focus and global shortcut hooks once stabilized without `eval`. |
| 8 | **Browser Media Playback, Web Audio Synthesis, PDF Print & Rich HTML Rendering** — Legacy `dioxus_document::eval` bridges in `audio_player`, `video_player`, `pdf_viewer`, `sound`, and `markdown` fail in zero-eval builds and rely on browser-only `HTMLMediaElement`, `AudioContext`, `window.print()`, and DOM clipboard APIs absent in SSR / Blitz. | Drive all playback, seek, zoom, rotation, repeat/shuffle, and sound cues through pure-Rust reactive Signals + native HTML `<video>`/`<svg>` RSX elements with sanitized URLs and zero `dangerous_inner_html` / `document::eval`. | `crates/ui/adoreka-headless/src/primitives/{audio_player,video_player,pdf_viewer,sound,markdown,qr_code}` | Attach typed `#[cfg(target_arch = "wasm32")]` `web_sys::HtmlMediaElement` / `AudioContext` adapters or native `dioxus-native` media backends as they stabilize. |
| 9 | **Browser Clipboard API (`navigator.clipboard.writeText`)** — Web clipboard access via `web_sys::Clipboard` exists only on `wasm32-unknown-unknown` browsers; native Blitz and SSR targets have no browser `Navigator` clipboard object. | Expose `copy_text_to_clipboard(text: &str) -> bool` backed by typed `#[cfg(target_arch = "wasm32")]` `web_sys::window().navigator().clipboard().write_text(text)` (zero `document::eval`), returning `false` cleanly on non-WASM targets so `CopyButton` and `CodeBlock` compile and render everywhere. | `crates/ui/adoreka-headless/src/core/dom.rs` | Wire a native clipboard adapter once `dioxus-native` / `dioxus-desktop` exposes a standard zero-eval clipboard hook. |
| 10 | **Styled UI Overlay `backdrop-filter`** — Blitz / Stylo has partial or no GPU backdrop-blur compositing for modal dialog, alert-dialog, drawer, command-palette, confirm-dialog, and media-lightbox scrims. | Declare solid `--kit-scrim` rgba backdrops first and progressively enhance `backdrop-filter: blur(8px)` strictly inside `@supports (backdrop-filter: blur(8px))`, wrapped in `@layer adoreka.components;` with zero `!important`. | `crates/ui/adoreka-components/assets/adoreka-ui-core.css`, `crates/ui/adoreka-components/assets/adoreka-ui-enterprise.css` | Remove `@supports` guards only after Blitz verifies native `backdrop-filter` rendering across desktop and mobile targets. |
| 11 | **Floating Positioner Viewport Measurement (`use_floating`)** — `getBoundingClientRect()` and window `scroll`/`resize` listeners exist only on `wasm32-unknown-unknown` browsers. | Compute pure-Rust flip/shift layout in `compute_floating_position` across all targets; gate DOM measurement and listener registration behind `#[cfg(target_arch = "wasm32")]` returning `None` on SSR/native/Blitz so `Popover`/`Tooltip` keep clean `data-side`/`data-align` attributes. | `crates/ui/adoreka-headless/src/core/floating.rs` | Wire a native layout rect callback once `dioxus-native` exposes anchor/popup bounding geometry. |
| 12 | **`WorldMap` `Canvas2D` Backend** — `web_sys::HtmlCanvasElement` and `Path2d` are browser-only (`wasm32`); Blitz/SSR targets have no HTML5 2D canvas surface. | `world_map::Root` defaults to `RendererMode::Svg`; when `RendererMode::Canvas` is requested outside `wasm32`, `WorldMapContext::active_renderer()` returns `"svg"` and renders the exact same `ProjectedWorldScene` via inline `<svg>` with zero `document::eval`. | `crates/charts/adoreka-charts/src/world_map/canvas/canvas2d.rs`, `crates/charts/adoreka-charts/src/world_map/canvas/mod.rs` | Opt into native Vello / Skia rendering once `dioxus-native` exposes a low-overhead vector painter API. |

---

## Logging Protocol for Future Waves

- **Wave 3B/3C (Styled UI & Platform Additions):** Log any additional CSS `@supports` fallbacks or typed `wasm32` `web_sys` media/clipboard/print paths added during the remaining primitive migrations.
