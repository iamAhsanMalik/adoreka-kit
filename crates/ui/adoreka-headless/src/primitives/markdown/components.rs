//! Safe RSX Markdown renderer component (zero `dangerous_inner_html`, zero `eval`).

use dioxus::prelude::*;

use super::parser::{InlineSpan, MarkdownBlock, parse_inline_spans, parse_markdown_blocks};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Markdown source string.
    pub source: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Renders Markdown source safely into semantic RSX elements.
#[component]
pub fn Root(props: RootProps) -> Element {
    let blocks = parse_markdown_blocks(&props.source);
    rsx! {
        article {
            "data-slot": "markdown",
            ..props.attributes,
            for (idx, block) in blocks.iter().enumerate() {
                match block {
                    MarkdownBlock::Heading { level: 1, text, id } => rsx! { h1 { key: "{idx}", id: "{id}", "{text}" } },
                    MarkdownBlock::Heading { level: 2, text, id } => rsx! { h2 { key: "{idx}", id: "{id}", "{text}" } },
                    MarkdownBlock::Heading { text, id, .. } => rsx! { h3 { key: "{idx}", id: "{id}", "{text}" } },
                    MarkdownBlock::Rule => rsx! { hr { key: "{idx}" } },
                    MarkdownBlock::ListItem(text) => rsx! { ul { key: "{idx}", li { InlineText { text: text.clone() } } } },
                    MarkdownBlock::Quote(text) => rsx! { blockquote { key: "{idx}", InlineText { text: text.clone() } } },
                    MarkdownBlock::Callout { kind, text } => rsx! {
                        aside {
                            key: "{idx}",
                            role: "note",
                            "data-slot": "markdown-callout",
                            "data-kind": kind.as_str(),
                            strong { "{kind.label()}: " }
                            InlineText { text: text.clone() }
                        }
                    },
                    MarkdownBlock::CodeBlock { language, code } => rsx! {
                        pre {
                            key: "{idx}",
                            "data-slot": "markdown-code",
                            "data-language": language.clone(),
                            code { "{code}" }
                        }
                    },
                    MarkdownBlock::Paragraph(text) => rsx! { p { key: "{idx}", InlineText { text: text.clone() } } },
                }
            }
        }
    }
}

#[component]
fn InlineText(text: String) -> Element {
    let spans = parse_inline_spans(&text);
    rsx! {
        for (idx, span) in spans.into_iter().enumerate() {
            match span {
                InlineSpan::Text(s) => rsx! { span { key: "{idx}", "{s}" } },
                InlineSpan::Code(s) => rsx! { code { key: "{idx}", "{s}" } },
                InlineSpan::Bold(s) => rsx! { strong { key: "{idx}", "{s}" } },
                InlineSpan::Link { label, url } => rsx! { a { key: "{idx}", href: "{url}", "{label}" } },
            }
        }
    }
}
