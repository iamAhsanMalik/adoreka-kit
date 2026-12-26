//! E2E & WCAG 2.2 AA Playwright parity harness (`#/harness`).

mod controls;
mod overlays;

use adoreka_kit::styled::{AdorekaStyles, AdorekaTheme, Button, ButtonSize, ButtonVariant};
use adoreka_kit::ui::ThemeMode;
use dioxus::prelude::*;

use controls::{ControlsHarness, SelectionFormsHarness};
use overlays::OverlaysWorkspaceHarness;

/// Mounts all 32 upstream benchmark primitives with stable `data-testid` hooks for Playwright.
#[component]
pub fn HarnessPage() -> Element {
    let mut dark = use_signal(|| false);
    let is_dark = *dark.read();
    let theme = if is_dark { ThemeMode::Dark } else { ThemeMode::Light };

    rsx! {
        AdorekaStyles {}
        AdorekaTheme {
            id: "harness-root",
            theme,
            style: "display: flex; flex-direction: column; gap: 1.5rem; padding: 1.5rem; border-radius: 8px;",
            header { style: "display: flex; align-items: center; justify-content: space-between;",
                h1 { style: "margin: 0; font-size: 1.25rem;", "Adoreka Kit Upstream Parity Harness" }
                Button {
                    "data-testid": "harness-theme-toggle",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| dark.set(!is_dark),
                    if is_dark { "Switch to Light" } else { "Switch to Dark" }
                }
            }
            ControlsHarness {}
            SelectionFormsHarness {}
            OverlaysWorkspaceHarness {}
        }
    }
}
