//! Copy-paste-ready `@layer adoreka.components` reference CSS snippets for UI doc pages.

use super::doc_shell::UiComponentEntry;

/// Returns the reference `@layer adoreka.components` CSS snippet for a UI component entry.
pub fn for_entry(entry: &UiComponentEntry) -> &'static str {
    for_group(entry.group)
}

/// Returns the reference `@layer adoreka.components` CSS snippet for a UI component group.
pub fn for_group(group: &str) -> &'static str {
    match group {
        "Styled Primitives" => STYLED_PRIMITIVES_CSS,
        "Selection & Search" => SELECTION_AND_SEARCH_CSS,
        "Date, Time & Color" => DATETIME_AND_COLOR_CSS,
        "Overlays & Dialogs" => OVERLAYS_AND_DIALOGS_CSS,
        "Navigation & Menus" => NAVIGATION_AND_MENUS_CSS,
        "Layout & Shell" => LAYOUT_AND_SHELL_CSS,
        "Feedback & Status" => FEEDBACK_AND_STATUS_CSS,
        "Data Display" => DATA_DISPLAY_CSS,
        "Media & Workspace" => MEDIA_AND_WORKSPACE_CSS,
        _ => ACTIONS_AND_FORMS_CSS,
    }
}

const STYLED_PRIMITIVES_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="button"] {
    min-height: var(--kit-h-control); padding: 0 1rem;
    border: 1px solid transparent; border-radius: var(--kit-radius);
    background: var(--kit-accent); color: var(--kit-on-accent);
  }
  [data-slot="button"]:hover:not(:disabled) { background: var(--kit-accent-hover); }
  [data-slot="button"][data-loading]:not([data-loading="false"]) { opacity: 0.72; }
  [data-slot="button"]:focus-visible,
  [data-slot="input"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
  [data-slot="badge"] {
    padding: 0.125rem 0.5rem; border-radius: var(--kit-radius-full);
    background: var(--kit-surface-subtle); border: 1px solid var(--kit-border);
    color: var(--kit-fg-secondary);
  }
  [data-slot="card"] {
    padding: 1.25rem; border-radius: var(--kit-radius-lg);
    background: var(--kit-surface); border: 1px solid var(--kit-border);
  }
  [data-slot="input"] {
    min-height: var(--kit-h-control); border-radius: var(--kit-radius);
    background: var(--kit-surface); border: 1px solid var(--kit-border); color: var(--kit-fg);
  }
  [data-slot="input"][data-invalid]:not([data-invalid="false"]) { border-color: var(--kit-danger); }
}"#;

const ACTIONS_AND_FORMS_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="checkbox"], [data-slot="switch"] {
    border: 1px solid var(--kit-border-strong); background: var(--kit-surface);
    border-radius: var(--kit-radius-sm);
  }
  [data-slot="switch"] { border-radius: var(--kit-radius-full); }
  [data-slot="checkbox"][data-checked]:not([data-checked="false"]),
  [data-slot="switch"][data-checked]:not([data-checked="false"]) {
    background: var(--kit-accent); border-color: var(--kit-accent); color: var(--kit-on-accent);
  }
  [data-slot="switch-thumb"] {
    background: var(--kit-surface); border-radius: var(--kit-radius-full);
  }
  [data-slot="checkbox"][data-disabled]:not([data-disabled="false"]),
  [data-slot="switch"][data-disabled]:not([data-disabled="false"]) {
    background: var(--kit-disabled-bg); color: var(--kit-fg-disabled);
  }
  [data-slot="field-control"][data-invalid]:not([data-invalid="false"]) {
    border-color: var(--kit-danger);
  }
  [data-slot="choice-card"][data-selected]:not([data-selected="false"]) {
    background: var(--kit-surface-selected); border-color: var(--kit-accent);
  }
  [data-slot="checkbox"]:focus-visible,
  [data-slot="switch"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
}"#;

const SELECTION_AND_SEARCH_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="select"], [data-slot="combobox-input"] {
    min-height: var(--kit-h-control); padding: 0 0.75rem; border-radius: var(--kit-radius);
    background: var(--kit-surface); border: 1px solid var(--kit-border); color: var(--kit-fg);
  }
  [data-slot="combobox-popup"] {
    background: var(--kit-surface-elevated); border: 1px solid var(--kit-border);
    border-radius: var(--kit-radius); box-shadow: var(--kit-shadow-md);
  }
  [data-slot="select-item"], [data-slot="combobox-item"] {
    padding: 0.45rem 0.75rem; border-radius: var(--kit-radius-sm); color: var(--kit-fg);
  }
  [data-slot="select-item"][data-highlighted]:not([data-highlighted="false"]),
  [data-slot="combobox-item"][data-highlighted]:not([data-highlighted="false"]) {
    background: var(--kit-surface-hover);
  }
  [data-slot="combobox-item"][data-selected]:not([data-selected="false"]) {
    background: var(--kit-surface-selected); font-weight: 600;
  }
  [data-slot="select-item"][data-disabled]:not([data-disabled="false"]) {
    color: var(--kit-fg-disabled);
  }
  [data-slot="select"]:focus-visible,
  [data-slot="combobox-input"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
}"#;

const DATETIME_AND_COLOR_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="calendar"] {
    padding: 0.75rem; border-radius: var(--kit-radius-lg);
    background: var(--kit-surface); border: 1px solid var(--kit-border); color: var(--kit-fg);
  }
  [data-slot="calendar-header"] { display: flex; align-items: center; justify-content: space-between; }
  [data-slot="calendar-grid"] { display: grid; grid-template-columns: repeat(7, 1fr); gap: 0.125rem; }
  [data-slot="calendar-day"] { border-radius: var(--kit-radius-sm); color: var(--kit-fg); }
  [data-slot="calendar-day"][data-today]:not([data-today="false"]) {
    border: 1px solid var(--kit-border-strong);
  }
  [data-slot="calendar-day"][data-in-range]:not([data-in-range="false"]) {
    background: var(--kit-surface-selected);
  }
  [data-slot="calendar-day"][data-selected]:not([data-selected="false"]) {
    background: var(--kit-accent); color: var(--kit-on-accent); font-weight: 600;
  }
  [data-slot="date-picker-trigger"] {
    min-height: var(--kit-h-control); border-radius: var(--kit-radius);
    background: var(--kit-surface); border: 1px solid var(--kit-border);
  }
  [data-slot="color-swatch"] {
    border-radius: var(--kit-radius-sm); border: 1px solid var(--kit-border-strong);
  }
  [data-slot="calendar-day"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 1px; }
}"#;

const OVERLAYS_AND_DIALOGS_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="dialog-backdrop"] { position: fixed; inset: 0; background: var(--kit-scrim); }
  [data-slot="dialog-popup"] {
    position: fixed; padding: 1.5rem; border-radius: var(--kit-radius-lg);
    border: 1px solid var(--kit-border); background: var(--kit-surface-elevated);
    color: var(--kit-fg); box-shadow: var(--kit-shadow-lg);
  }
  [data-slot="dialog-title"] { margin: 0 0 0.5rem; font-weight: 600; color: var(--kit-fg); }
  [data-slot="dialog-description"] { margin: 0 0 1rem; color: var(--kit-fg-secondary); }
  [data-slot="popover-popup"] {
    padding: 0.75rem; border-radius: var(--kit-radius); border: 1px solid var(--kit-border);
    background: var(--kit-surface-elevated); box-shadow: var(--kit-shadow-md);
  }
  [data-slot="tooltip-popup"] {
    padding: 0.35rem 0.6rem; border-radius: var(--kit-radius-sm);
    background: var(--kit-accent); color: var(--kit-on-accent);
  }
  [data-slot="dialog-close"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
}"#;

const NAVIGATION_AND_MENUS_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="tabs-list"] {
    display: flex; gap: 0.25rem; border-bottom: 1px solid var(--kit-border);
  }
  [data-slot="tabs-tab"] {
    padding: 0.5rem 0.85rem; color: var(--kit-fg-secondary);
    border-bottom: 2px solid transparent;
  }
  [data-slot="tabs-tab"][data-selected]:not([data-selected="false"]) {
    color: var(--kit-fg); border-bottom-color: var(--kit-accent); font-weight: 600;
  }
  [data-slot="tabs-tab"][data-disabled]:not([data-disabled="false"]) {
    color: var(--kit-fg-disabled);
  }
  [data-slot="breadcrumb-list"] { display: flex; align-items: center; gap: 0.4rem; list-style: none; }
  [data-slot="breadcrumb-link"] { color: var(--kit-fg-secondary); }
  [data-slot="dropdown-menu-popup"] {
    background: var(--kit-surface-elevated); border: 1px solid var(--kit-border);
    border-radius: var(--kit-radius); box-shadow: var(--kit-shadow-md);
  }
  [data-slot="tabs-tab"]:focus-visible,
  [data-slot="breadcrumb-link"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
}"#;

const LAYOUT_AND_SHELL_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="accordion-item"] {
    border-bottom: 1px solid var(--kit-border); background: var(--kit-surface);
  }
  [data-slot="accordion-trigger"] {
    width: 100%; display: flex; align-items: center; justify-content: space-between;
    padding: 0.85rem 1rem; color: var(--kit-fg); background: transparent;
  }
  [data-slot="accordion-content"] { padding: 0 1rem 1rem; color: var(--kit-fg-secondary); }
  [data-slot="accordion-content"][data-closed]:not([data-closed="false"]) { display: none; }
  [data-slot="app-shell-sidebar"] {
    background: var(--kit-surface-subtle); border-right: 1px solid var(--kit-border);
  }
  [data-slot="accordion-trigger"]:focus-visible,
  [data-slot="collapsible-trigger"]:focus-visible {
    outline: 2px solid var(--kit-focus); outline-offset: -2px;
  }
}"#;

const FEEDBACK_AND_STATUS_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="alert"] {
    padding: 0.85rem 1rem; border-radius: var(--kit-radius);
    background: var(--kit-surface-subtle); border: 1px solid var(--kit-border); color: var(--kit-fg);
  }
  [data-slot="alert"][data-tone="warning"] {
    background: var(--kit-warning-soft); border-color: var(--kit-warning-border); color: var(--kit-warning);
  }
  [data-slot="alert"][data-tone="danger"] {
    background: var(--kit-danger-soft); border-color: var(--kit-danger-border); color: var(--kit-danger);
  }
  [data-slot="progress"] {
    height: 8px; border-radius: var(--kit-radius-full);
    background: var(--kit-surface-subtle); overflow: hidden;
  }
  [data-slot="progress-indicator"] { height: 100%; background: var(--kit-accent); }
  [data-slot="toast"] {
    padding: 0.85rem 1rem; border-radius: var(--kit-radius); border: 1px solid var(--kit-border);
    background: var(--kit-surface-elevated); box-shadow: var(--kit-shadow-lg);
  }
  [data-slot="toast"][data-type="success"] {
    border-color: var(--kit-success-border); color: var(--kit-success);
  }
}"#;

const DATA_DISPLAY_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="avatar"] {
    width: 2.25rem; height: 2.25rem; border-radius: var(--kit-radius-full);
    background: var(--kit-surface-subtle); border: 1px solid var(--kit-border); color: var(--kit-fg);
  }
  [data-slot="code-block"] {
    border-radius: var(--kit-radius); font-family: var(--kit-font-mono);
    background: var(--kit-surface-subtle); border: 1px solid var(--kit-border);
  }
  [data-slot="code-block-header"] {
    padding: 0.5rem 0.75rem; border-bottom: 1px solid var(--kit-border); color: var(--kit-fg-muted);
  }
  [data-slot="tree-view-trigger"] {
    padding: 0.35rem 0.5rem; border-radius: var(--kit-radius-sm); color: var(--kit-fg);
  }
  [data-slot="tree-view-trigger"][data-selected]:not([data-selected="false"]) {
    background: var(--kit-surface-selected); font-weight: 600;
  }
  [data-slot="tree-view-trigger"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 1px; }
}"#;

const MEDIA_AND_WORKSPACE_CSS: &str = r#"@layer adoreka.tokens, adoreka.components;
@layer adoreka.components {
  [data-slot="carousel-indicator"] {
    width: 0.5rem; height: 0.5rem; border-radius: var(--kit-radius-full);
    background: var(--kit-border-strong);
  }
  [data-slot="carousel-indicator"][data-active]:not([data-active="false"]) {
    width: 1.25rem; background: var(--kit-accent);
  }
  [data-slot="editor"] {
    border-radius: var(--kit-radius); font-family: var(--kit-font-mono);
    background: var(--kit-surface); border: 1px solid var(--kit-border);
  }
  [data-slot="editor-gutter"] {
    background: var(--kit-surface-subtle); border-right: 1px solid var(--kit-border);
    color: var(--kit-fg-muted);
  }
  [data-slot="audio-player"], [data-slot="qr-code"] {
    background: var(--kit-surface); border: 1px solid var(--kit-border);
    border-radius: var(--kit-radius);
  }
  [data-slot="qr-overlay"] {
    background: var(--kit-surface); border: 1px solid var(--kit-border-strong);
    border-radius: var(--kit-radius-full); color: var(--kit-fg);
  }
  [data-slot="carousel-indicator"]:focus-visible { outline: 2px solid var(--kit-focus); outline-offset: 2px; }
}"#;
