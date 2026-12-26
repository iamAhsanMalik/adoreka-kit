//! Styled compound `Card` surface primitives.

use dioxus::prelude::*;

/// Surface elevation style emitted via `data-variant` on [`Card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardVariant {
    /// Standard bordered card with subtle shadow.
    #[default]
    Default,
    /// Raised card surface with stronger elevation shadow.
    Elevated,
    /// Low-contrast tinted surface with no border.
    Subtle,
    /// Transparent card with a crisp outline border.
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
    rsx! {
        div {
            class,
            "data-slot": "card",
            "data-variant": variant.as_str(),
            ..attributes,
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
    rsx! {
        div { class, "data-slot": "card-header", ..attributes, {children} }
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
    rsx! {
        h3 { class, "data-slot": "card-title", ..attributes, {children} }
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
    rsx! {
        p { class, "data-slot": "card-description", ..attributes, {children} }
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
    rsx! {
        div { class, "data-slot": "card-content", ..attributes, {children} }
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
    rsx! {
        div { class, "data-slot": "card-footer", ..attributes, {children} }
    }
}

pub use Card as Root;
pub use CardContent as Content;
pub use CardDescription as Description;
pub use CardFooter as Footer;
pub use CardHeader as Header;
pub use CardTitle as Title;
