//! Headless compound `Card` surface primitives.

use dioxus::prelude::*;

use crate::core::attributes::merge_class_attributes;

/// Semantic surface variant emitted via `data-variant` on [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardVariant {
    /// Default card surface token.
    #[default]
    Default,
    /// Elevated emphasis surface token.
    Elevated,
    /// Low-emphasis subtle surface token.
    Subtle,
    /// Outlined surface token.
    Outline,
}

impl CardVariant {
    /// Returns the canonical lowercase variant token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Elevated => "elevated",
            Self::Subtle => "subtle",
            Self::Outline => "outline",
        }
    }
}

/// Top-level card container.
#[component]
pub fn Card(
    /// Surface style variant.
    #[props(default)]
    variant: CardVariant,
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Card header, content, and footer subparts.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        div {
            "data-slot": "card",
            "data-variant": variant.as_str(),
            ..merged_attrs,
            {children}
        }
    }
}

/// Card header layout slot.
#[component]
pub fn CardHeader(
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the header container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Title, description, or header actions.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        div { "data-slot": "card-header", ..merged_attrs, {children} }
    }
}

/// Card title heading element (`<h3>`).
#[component]
pub fn CardTitle(
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the heading element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Title text.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        h3 { "data-slot": "card-title", ..merged_attrs, {children} }
    }
}

/// Supporting description copy inside [`CardHeader`].
#[component]
pub fn CardDescription(
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the paragraph element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Description text.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        p { "data-slot": "card-description", ..merged_attrs, {children} }
    }
}

/// Main body content area inside [`Card`].
#[component]
pub fn CardContent(
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the content container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Body content.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        div { "data-slot": "card-content", ..merged_attrs, {children} }
    }
}

/// Footer action area rendered beneath a divider inside [`Card`].
#[component]
pub fn CardFooter(
    /// Optional additional CSS class names.
    #[props(default)]
    class: Option<String>,
    /// Additional attributes forwarded to the footer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
    /// Footer actions or metadata.
    children: Element,
) -> Element {
    let merged_attrs = merge_class_attributes(class, attributes);
    rsx! {
        div { "data-slot": "card-footer", ..merged_attrs, {children} }
    }
}

pub use Card as Root;
pub use CardContent as Content;
pub use CardDescription as Description;
pub use CardFooter as Footer;
pub use CardHeader as Header;
pub use CardTitle as Title;
