//! Shared per-component documentation page shell with `[Styled | Headless]` live toggle.

use adoreka_kit::styled::{AdorekaStyles, AdorekaTheme, UiDensity};
use adoreka_kit::ui::ThemeMode;
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::docs_components::{DataAttrsTable, KeyTable};

/// Static API metadata powering a single dedicated UI component doc page.
#[derive(Clone, Copy)]
pub struct ComponentDocSpec {
    /// Sidebar/eyebrow category label.
    pub category: &'static str,
    /// Human-readable component name.
    pub title: &'static str,
    /// Concise summary of capabilities and variants.
    pub description: &'static str,
    /// Optional status badge (e.g. `"5 variants"`, `"WAI-ARIA"`).
    pub badge: Option<&'static str>,
    /// Copyable Styled usage snippet.
    pub styled_code: &'static str,
    /// Copyable Headless usage snippet.
    pub headless_code: &'static str,
    /// Compound RSX anatomy tree snippet.
    pub anatomy: &'static str,
    /// Compound parts table rows.
    pub parts: &'static [PartRow],
    /// Primary props table rows.
    pub props: &'static [PropRow],
    /// Variants, enums, sizes, or modes table rows.
    pub variants_info: &'static [PropRow],
    /// Emitted `data-slot` and `data-*` state attributes.
    pub data_attrs: &'static [DataAttrRow],
    /// Keyboard interaction shortcuts table.
    pub keys: &'static [KeyRow],
    /// WAI-ARIA & accessibility implementation notes.
    pub a11y_notes: &'static str,
}

/// Registry entry binding navigation metadata, static docs spec, and interactive renderer.
#[derive(Clone, Copy)]
pub struct UiComponentEntry {
    /// Internal page id (e.g. `"ui-button"`, `"ui-search-field"`).
    pub id: &'static str,
    /// Canonical hash path without leading `#` (e.g. `"/ui/button"`).
    pub hash: &'static str,
    /// Sidebar & catalog card label.
    pub label: &'static str,
    /// Sidebar group & catalog filter category.
    pub group: &'static str,
    /// Optional badge shown in sidebar/catalog.
    pub badge: Option<&'static str>,
    /// Short card summary shown in the visual catalog.
    pub summary: &'static str,
    /// Complete API reference specification.
    pub spec: &'static ComponentDocSpec,
    /// Live interactive demo renderer receiving `styled: bool`.
    pub render: fn(bool) -> Element,
}

impl PartialEq for UiComponentEntry {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// Standardized full-featured documentation page for every UI component.
#[component]
pub fn ComponentDocPage(entry: &'static UiComponentEntry) -> Element {
    let mut styled = use_signal(|| true);
    let mut dark_preview = use_signal(|| dx_docs_kit::browser::load_theme() == ColorTheme::Dark);
    let mut compact = use_signal(|| false);

    let is_styled = *styled.read();
    let is_dark = *dark_preview.read();
    let is_compact = *compact.read();
    let theme = if is_dark { ThemeMode::Dark } else { ThemeMode::Light };
    let density = if is_compact { UiDensity::Compact } else { UiDensity::Comfortable };
    let spec = entry.spec;

    rsx! {
        section { id: "overview", class: "dx-doc-section",
            DocHeader {
                eyebrow: spec.category,
                title: spec.title,
                description: spec.description,
                badge: spec.badge,
            }
        }
        section { id: "playground", class: "dx-doc-section",
            PreviewWindow {
                title: "Interactive Playground & All Variants",
                code: spec.styled_code,
                headless_code: Some(spec.headless_code),
                styled: Some(is_styled),
                on_styled_change: Some(EventHandler::new(move |next| styled.set(next))),
                toolbar: Some(rsx! {
                    DemoControlGroup {
                        label: Some("Theme"),
                        DemoControlButton { active: !is_dark, on_click: move |()| dark_preview.set(false), label: "Light" }
                        DemoControlButton { active: is_dark, on_click: move |()| dark_preview.set(true), label: "Dark" }
                    }
                    DemoControlGroup {
                        label: Some("Density"),
                        DemoControlButton { active: !is_compact, on_click: move |()| compact.set(false), label: "Comfortable" }
                        DemoControlButton { active: is_compact, on_click: move |()| compact.set(true), label: "Compact" }
                    }
                }),
                if is_styled {
                    AdorekaStyles {}
                    AdorekaTheme {
                        theme,
                        density,
                        style: "width: 100%; box-sizing: border-box; padding: 1.5rem; border-radius: 8px; display: flex; flex-direction: column; gap: 1rem; overflow-x: visible;",
                        {(entry.render)(true)}
                    }
                } else {
                    div {
                        style: "width: 100%; box-sizing: border-box; display: flex; flex-direction: column; gap: 1rem;",
                        {(entry.render)(false)}
                    }
                }
            }
        }
        section { id: "anatomy", class: "dx-doc-section",
            h2 { class: "dx-h2", "Anatomy & Parts" }
            CodeBlock { title: "Compound Structure", code: spec.anatomy }
            PartsTable { rows: spec.parts }
        }
        section { id: "props", class: "dx-doc-section",
            h2 { class: "dx-h2", "Props & Variants" }
            PropsTable { rows: spec.props }
            if !spec.variants_info.is_empty() {
                h3 { class: "dx-h3", "Variants, Sizes & Enums" }
                PropsTable { rows: spec.variants_info }
            }
        }
        section { id: "styling", class: "dx-doc-section",
            h2 { class: "dx-h2", "Styling & Data Attributes" }
            p { class: "dx-p",
                "Target stable data-slot and state attributes below with your own CSS/Tailwind, or enable feature \"ui-styled\" to load layered @layer adoreka.tokens, adoreka.components; rules."
            }
            DataAttrsTable { rows: spec.data_attrs }
        }
        section { id: "accessibility", class: "dx-doc-section",
            h2 { class: "dx-h2", "Accessibility & Keyboard" }
            p { class: "dx-p", "{spec.a11y_notes}" }
            if !spec.keys.is_empty() {
                KeyTable { rows: spec.keys }
            }
        }
    }
}
