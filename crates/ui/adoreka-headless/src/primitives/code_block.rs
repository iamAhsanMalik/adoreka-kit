//! Headless code-block display primitive with optional line numbers and copy button.

use dioxus::prelude::*;

use crate::core::data_flag;
use crate::primitives::copy_button::CopyButton;

/// Semantic code display block with optional header metadata, line numbers, and copy control.
#[component]
pub fn CodeBlock(
    /// Raw source text rendered inside `<pre><code>`.
    code: String,
    /// Optional language label emitted via `data-language`.
    #[props(default)]
    language: Option<String>,
    /// Optional filename or snippet title shown in the header bar.
    #[props(default)]
    title: Option<String>,
    /// Renders one-based line numbers when `true`.
    #[props(default = false)]
    show_line_numbers: bool,
    /// Shows an accessible [`CopyButton`] when `true`.
    #[props(default = true)]
    copyable: bool,
    /// Invoked with the code text when copied.
    #[props(default)]
    on_copy: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let has_header = title.is_some() || language.is_some() || copyable;
    let pre_label = match (&title, &language) {
        (Some(t), _) => format!("Code: {t}"),
        (None, Some(l)) => format!("{l} code"),
        (None, None) => "Code block".to_owned(),
    };
    let lang_attr = language.clone();
    let lines: Vec<String> = if show_line_numbers {
        code.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned()).collect()
    } else {
        Vec::new()
    };
    let last_line_idx = lines.len().saturating_sub(1);

    rsx! {
        div {
            "data-slot": "code-block",
            "data-language": lang_attr,
            "data-line-numbers": data_flag(show_line_numbers),
            ..attributes,
            if has_header {
                div {
                    "data-slot": "code-block-header",
                    if let Some(title_text) = title {
                        span { "data-slot": "code-block-title", {title_text} }
                    }
                    if let Some(lang) = language {
                        span { "data-slot": "code-block-language", {lang} }
                    }
                    if copyable {
                        CopyButton {
                            text: code.clone(),
                            aria_label: "Copy code".to_owned(),
                            on_copied: on_copy,
                        }
                    }
                }
            }
            pre {
                tabindex: "0",
                "aria-label": pre_label,
                "data-slot": "code-block-pre",
                if show_line_numbers {
                    code {
                        "data-slot": "code-block-code",
                        for (idx, line) in lines.into_iter().enumerate() {
                            span {
                                key: "{idx}",
                                "data-slot": "code-block-line",
                                span {
                                    "data-slot": "code-block-line-number",
                                    aria_hidden: "true",
                                    "{idx.saturating_add(1)}"
                                }
                                span { "data-slot": "code-block-line-text", {line} }
                                if idx < last_line_idx {
                                    "\n"
                                }
                            }
                        }
                    }
                } else {
                    code { "data-slot": "code-block-code", {code} }
                }
            }
        }
    }
}
