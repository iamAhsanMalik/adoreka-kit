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

enum GroupedBlock<'a> {
    Single(&'a MarkdownBlock),
    List(Vec<&'a str>),
}

fn group_blocks(blocks: &[MarkdownBlock]) -> Vec<GroupedBlock<'_>> {
    let mut out = Vec::new();
    for block in blocks {
        match block {
            MarkdownBlock::ListItem(text) => {
                if let Some(GroupedBlock::List(items)) = out.last_mut() {
                    items.push(text.as_str());
                } else {
                    out.push(GroupedBlock::List(vec![text.as_str()]));
                }
            }
            other => out.push(GroupedBlock::Single(other)),
        }
    }
    out
}

/// Renders Markdown source safely into semantic RSX elements.
#[component]
pub fn Root(props: RootProps) -> Element {
    let source_prop = props.source;
    let mut source_sig = use_signal(|| source_prop.clone());
    use_effect(use_reactive!(|(source_prop,)| {
        if *source_sig.peek() != source_prop {
            source_sig.set(source_prop.clone());
        }
    }));
    let blocks = use_memo(move || parse_markdown_blocks(&source_sig.read()));
    let blocks_ref = blocks.read();
    let grouped = group_blocks(&blocks_ref);
    rsx! {
        article {
            "data-slot": "markdown",
            ..props.attributes,
            for (idx, entry) in grouped.into_iter().enumerate() {
                match entry {
                    GroupedBlock::List(items) => rsx! {
                        ul {
                            key: "{idx}",
                            for (li_idx, text) in items.into_iter().enumerate() {
                                li { key: "{li_idx}", InlineText { text: text.to_string() } }
                            }
                        }
                    },
                    GroupedBlock::Single(MarkdownBlock::Heading { level, text, id }) => {
                        render_heading(idx, *level, id, text)
                    }
                    GroupedBlock::Single(MarkdownBlock::Rule) => rsx! { hr { key: "{idx}" } },
                    GroupedBlock::Single(MarkdownBlock::ListItem(text)) => rsx! { ul { key: "{idx}", li { InlineText { text: text.clone() } } } },
                    GroupedBlock::Single(MarkdownBlock::Quote(text)) => rsx! { blockquote { key: "{idx}", InlineText { text: text.clone() } } },
                    GroupedBlock::Single(MarkdownBlock::Callout { kind, text }) => rsx! {
                        aside {
                            key: "{idx}",
                            role: "note",
                            "data-slot": "markdown-callout",
                            "data-kind": kind.as_str(),
                            strong { "{kind.label()}: " }
                            InlineText { text: text.clone() }
                        }
                    },
                    GroupedBlock::Single(MarkdownBlock::CodeBlock { language, code }) => rsx! {
                        pre {
                            key: "{idx}",
                            tabindex: "0",
                            "data-slot": "markdown-code",
                            "data-language": language.clone(),
                            code { "{code}" }
                        }
                    },
                    GroupedBlock::Single(MarkdownBlock::Paragraph(text)) => rsx! { p { key: "{idx}", InlineText { text: text.clone() } } },
                }
            }
        }
    }
}

fn render_heading(idx: usize, level: u8, id: &str, text: &str) -> Element {
    let text = text.to_string();
    match level {
        1 => rsx! { h1 { key: "{idx}", id: "{id}", InlineText { text } } },
        2 => rsx! { h2 { key: "{idx}", id: "{id}", InlineText { text } } },
        3 => rsx! { h3 { key: "{idx}", id: "{id}", InlineText { text } } },
        4 => rsx! { h4 { key: "{idx}", id: "{id}", InlineText { text } } },
        5 => rsx! { h5 { key: "{idx}", id: "{id}", InlineText { text } } },
        _ => rsx! { h6 { key: "{idx}", id: "{id}", InlineText { text } } },
    }
}

#[component]
fn InlineText(text: String) -> Element {
    let spans = parse_inline_spans(&text);
    rsx! {
        for (idx, span) in spans.into_iter().enumerate() {
            match span {
                InlineSpan::Text(s) => rsx! { Fragment { key: "{idx}", "{s}" } },
                InlineSpan::Code(s) => rsx! { code { key: "{idx}", "{s}" } },
                InlineSpan::Bold(s) => rsx! { strong { key: "{idx}", "{s}" } },
                InlineSpan::Link { label, url } => rsx! { a { key: "{idx}", href: "{url}", "{label}" } },
            }
        }
    }
}
