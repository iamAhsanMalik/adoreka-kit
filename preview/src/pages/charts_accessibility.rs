//! Zero-live-chart guide page: Accessibility, WAI-ARIA & WCAG 2.2 AA Parity.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::tokens_a11y::KEYBOARD_ROWS;
use crate::docs_components::KeyTable;

const ARIA_ROWS: &[PartRow] = &[
    PartRow {
        name: "role=\"img\" + aria-roledescription + tabindex=\"0\"",
        role: "Canvas",
        desc: "Makes every chart and map reachable via Tab and navigable via Arrow/Home/End/Escape keys.",
    },
    PartRow {
        name: "table[data-chart-a11y-table]",
        role: "Canvas",
        desc: "Visually-hidden semantic data table with <caption>, <thead>, and row headers for screen readers.",
    },
    PartRow {
        name: "role=\"status\" + aria-live=\"polite\"",
        role: "Tooltip",
        desc: "Announces active category and country values to screen readers without stealing focus.",
    },
    PartRow {
        name: "aria-pressed=\"true|false\"",
        role: "Legend & Toggles",
        desc: "Communicates toggle state for series filters, map pins, projection, and opt-in auto-rotate.",
    },
];

/// Accessibility & ARIA guide page (0 live charts).
#[component]
pub fn ChartsAccessibilityPage() -> Element {
    rsx! {
        section { id: "wcag-summary", class: "dx-doc-section",
            DocHeader {
                eyebrow: "Charts · Accessibility",
                title: "Accessibility & ARIA",
                description: "Keyboard-navigable canvases, screen-reader data tables, WCAG 2.2.2 opt-in map motion, and static CI guardrails.",
            }
            p { class: "dx-p",
                "All interactive canvases are keyboard-focusable (`tabindex=\"0\"`), tooltips announce updates via `aria-live=\"polite\"`, `WorldMap` defaults to `auto_rotate: false` (WCAG 2.2.2), and every `chart::Canvas` ships a semantic `<table>` fallback."
            }
        }

        section { id: "keyboard-nav", class: "dx-doc-section",
            h2 { class: "dx-h2", "Keyboard Shortcuts" }
            KeyTable { rows: KEYBOARD_ROWS }
        }

        section { id: "aria-roles", class: "dx-doc-section",
            h2 { class: "dx-h2", "ARIA & Screen Reader Roles" }
            PartsTable { rows: ARIA_ROWS }
        }
    }
}
