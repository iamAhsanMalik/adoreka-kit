//! Lightweight structured text and code block viewer primitives.

use dioxus::prelude::*;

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

/// Renders parsed [`TextBlock`] nodes without raw HTML injection.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let blocks = parse_markdown_blocks(&props.source);
    rsx! {
        div {
            "data-slot": "text-view-content",
            ..props.attributes,
            for (idx, block) in blocks.iter().enumerate() {
                match block {
                    TextBlock::Heading(1, text) => rsx! { h1 { key: "{idx}", "{text}" } },
                    TextBlock::Heading(_, text) => rsx! { h2 { key: "{idx}", "{text}" } },
                    TextBlock::Quote(text) => rsx! { blockquote { key: "{idx}", "{text}" } },
                    TextBlock::Code(text) => rsx! { pre { key: "{idx}", code { "{text}" } } },
                    TextBlock::Paragraph(text) => rsx! { p { key: "{idx}", "{text}" } },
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
            "data-slot": "text-view-code",
            "data-language": props.language,
            ..props.attributes,
            code { {props.children} }
        }
    }
}
