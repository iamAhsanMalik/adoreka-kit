//! Safe pure-Rust Markdown parser, TOC extractor, and RSX renderer primitives.

mod components;
mod parser;

pub use components::{Root, RootProps};
pub use parser::{
    InlineSpan, MarkdownBlock, MarkdownCalloutKind, TocItem, extract_toc, is_safe_markdown_url,
    parse_inline_spans, parse_markdown_blocks, slugify_heading,
};
