//! Reusable API reference table components for the unified docs hub.

use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

use crate::charts_data::chart_api::{
    CHART_ANATOMY, CHART_DATA_ATTRS, CHART_PARTS, CHART_ROOT_PROPS,
};
use crate::charts_data::tokens_a11y::CSS_TOKENS;
use crate::charts_data::{DataAttrRow, KeyRow, TokenRow};

/// Renders a semantic `data-*` attribute reference table using `dx-docs-kit` table styles.
#[component]
pub fn DataAttrsTable(rows: &'static [DataAttrRow]) -> Element {
    rsx! {
        div { class: "kit-table-scroll",
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "ATTRIBUTE" }
                        th { "VALUES" }
                        th { "ELEMENT" }
                        th { "DESCRIPTION" }
                    }
                }
                tbody {
                    for row in rows {
                        tr { key: "{row.attr}",
                            td { code { class: "kit-inline-code", "{row.attr}" } }
                            td { code { class: "kit-inline-code", "{row.values}" } }
                            td { code { class: "kit-inline-code", "{row.target}" } }
                            td { "{row.desc}" }
                        }
                    }
                }
            }
        }
    }
}

/// Renders a CSS custom property token table with dark and light color swatches.
#[component]
pub fn TokensTable(rows: &'static [TokenRow]) -> Element {
    rsx! {
        div { class: "kit-table-scroll",
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "CSS TOKEN" }
                        th { "DARK" }
                        th { "LIGHT" }
                        th { "USAGE" }
                    }
                }
                tbody {
                    for row in rows {
                        tr { key: "{row.token}",
                            td { code { class: "kit-inline-code", "{row.token}" } }
                            td {
                                span {
                                    class: "dx-token-swatch",
                                    style: "background:{row.dark}",
                                    "aria-hidden": "true",
                                }
                                code { class: "kit-inline-code", "{row.dark}" }
                            }
                            td {
                                span {
                                    class: "dx-token-swatch",
                                    style: "background:{row.light}",
                                    "aria-hidden": "true",
                                }
                                code { class: "kit-inline-code", "{row.light}" }
                            }
                            td { "{row.usage}" }
                        }
                    }
                }
            }
        }
    }
}

/// Renders a keyboard shortcut reference table with `<kbd>` keycaps.
#[component]
pub fn KeyTable(rows: &'static [KeyRow]) -> Element {
    rsx! {
        div { class: "kit-table-scroll",
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "KEY" }
                        th { "SCOPE" }
                        th { "BEHAVIOR" }
                    }
                }
                tbody {
                    for row in rows {
                        tr { key: "{row.key}",
                            td { kbd { class: "dx-kbd", "{row.key}" } }
                            td { code { class: "kit-inline-code", "{row.scope}" } }
                            td { "{row.behavior}" }
                        }
                    }
                }
            }
        }
    }
}

/// Shared reference footer for every interactive `chart::*` documentation page.
#[component]
pub fn ChartReferenceSections() -> Element {
    rsx! {
        section { id: "anatomy", class: "dx-doc-section",
            h2 { class: "dx-h2", "Anatomy & Parts" }
            p { class: "dx-p",
                "Compose chart primitives declaratively inside chart::Root. Static geometry stays memoized while Tooltip and hover overlays react independently."
            }
            CodeBlock { title: "Anatomy", code: CHART_ANATOMY }
            PartsTable { rows: CHART_PARTS }
        }
        section { id: "props-ref", class: "dx-doc-section",
            h2 { class: "dx-h2", "Props Reference" }
            PropsTable { rows: CHART_ROOT_PROPS }
        }
        section { id: "data-attributes", class: "dx-doc-section",
            h2 { class: "dx-h2", "Data Attributes" }
            DataAttrsTable { rows: CHART_DATA_ATTRS }
        }
        section { id: "css-variables", class: "dx-doc-section",
            h2 { class: "dx-h2", "CSS Variables" }
            TokensTable { rows: CSS_TOKENS }
        }
    }
}
