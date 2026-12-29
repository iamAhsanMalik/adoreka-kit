//! Lightweight structured text and code block viewer primitives.

use dioxus::prelude::*;

use crate::primitives::markdown::{self, InlineSpan, MarkdownBlock, parse_inline_spans};

/// Block token emitted by [`parse_markdown_blocks`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextBlock {
    /// Heading level (`1..=6`) and plain text.
    Heading(u8, String),
    /// Body paragraph text.
    Paragraph(String),
    /// Fenced code block body.
    Code(String),
    /// Blockquote text.
    Quote(String),
}

/// Parses simplified Markdown into safe [`TextBlock`] entries.
pub fn parse_markdown_blocks(source: &str) -> Vec<TextBlock> {
    let mut blocks = Vec::new();
    let mut in_code = false;
    let mut code_buf = String::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            if in_code {
                blocks.push(TextBlock::Code(code_buf.trim_end().to_string()));
                code_buf.clear();
            }
            in_code = !in_code;
        } else if in_code {
            code_buf.push_str(line);
            code_buf.push('\n');
        } else if let Some(rest) = trimmed.strip_prefix("# ") {
            blocks.push(TextBlock::Heading(1, rest.to_string()));
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            blocks.push(TextBlock::Heading(2, rest.to_string()));
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            blocks.push(TextBlock::Quote(rest.to_string()));
        } else if !trimmed.is_empty() {
            blocks.push(TextBlock::Paragraph(trimmed.to_string()));
        }
    }
    if in_code && !code_buf.is_empty() {
        blocks.push(TextBlock::Code(code_buf.trim_end().to_string()));
    }
    blocks
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Content`] or [`CodeBlock`] elements.
    pub children: Element,
}

/// Top-level structured text viewer wrapper.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! { article { "data-slot": "text-view", ..props.attributes, {props.children} } }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Simplified Markdown source rendered safely as RSX blocks.
    pub source: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Renders sanitized Markdown blocks without raw HTML injection.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let source_prop = props.source;
    let mut source_sig = use_signal(|| source_prop.clone());
    use_effect(use_reactive!(|(source_prop,)| {
        if *source_sig.peek() != source_prop {
            source_sig.set(source_prop.clone());
        }
    }));
    let blocks = use_memo(move || markdown::parse_markdown_blocks(&source_sig.read()));
    let blocks_ref = blocks.read();
    let grouped = group_blocks(&blocks_ref);
    rsx! {
        div {
            "data-slot": "text-view-content",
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
                    GroupedBlock::Single(block) => render_block(idx, block),
                }
            }
        }
    }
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

fn render_block(idx: usize, block: &MarkdownBlock) -> Element {
    match block {
        MarkdownBlock::Heading { level: 1, text, id } => {
            rsx! { h1 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Heading { level: 2, text, id } => {
            rsx! { h2 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Heading { level: 3, text, id } => {
            rsx! { h3 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Heading { level: 4, text, id } => {
            rsx! { h4 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Heading { level: 5, text, id } => {
            rsx! { h5 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Heading { text, id, .. } => {
            rsx! { h6 { key: "{idx}", id: "{id}", InlineText { text: text.clone() } } }
        }
        MarkdownBlock::Rule => rsx! { hr { key: "{idx}" } },
        MarkdownBlock::ListItem(text) => {
            rsx! { ul { key: "{idx}", li { InlineText { text: text.clone() } } } }
        }
        MarkdownBlock::Quote(text) => {
            rsx! { blockquote { key: "{idx}", InlineText { text: text.clone() } } }
        }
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
                tabindex: "0",
                "data-slot": "text-view-code",
                "data-language": language.clone(),
                code { "{code}" }
            }
        },
        MarkdownBlock::Paragraph(text) => {
            rsx! { p { key: "{idx}", InlineText { text: text.clone() } } }
        }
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
                InlineSpan::Link { label, url } => {
                    rsx! { a { key: "{idx}", href: "{url}", "{label}" } }
                }
            }
        }
    }
}

/// Props for [`CodeBlock`].
#[derive(Props, Clone, PartialEq)]
pub struct CodeBlockProps {
    /// Optional language label emitted as `data-language`.
    #[props(default)]
    pub language: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Code text.
    pub children: Element,
}

/// Preformatted code block container (`<pre><code>`).
#[component]
pub fn CodeBlock(props: CodeBlockProps) -> Element {
    rsx! {
        pre {
            tabindex: "0",
            "data-slot": "text-view-code",
            "data-language": props.language,
            ..props.attributes,
            code { {props.children} }
        }
    }
}
