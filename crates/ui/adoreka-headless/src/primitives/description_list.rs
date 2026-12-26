//! Semantic description list primitives (`<dl>`, `<dt>`, `<dd>`).

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] pairs.
    pub children: Element,
}

/// Top-level description list (`<dl>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! { dl { "data-slot": "description-list", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Term`] and [`Details`] elements.
    pub children: Element,
}

/// Grouping wrapper for one term/description pair inside `<dl>`.
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! { div { "data-slot": "description-list-item", ..props.attributes, {props.children} } }
}

/// Props for [`Term`].
#[derive(Props, Clone, PartialEq)]
pub struct TermProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Term label text.
    pub children: Element,
}

/// Semantic description term (`<dt>`).
#[component]
pub fn Term(props: TermProps) -> Element {
    rsx! { dt { "data-slot": "description-list-term", ..props.attributes, {props.children} } }
}

/// Props for [`Details`].
#[derive(Props, Clone, PartialEq)]
pub struct DetailsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Description details content.
    pub children: Element,
}

/// Semantic description value (`<dd>`).
#[component]
pub fn Details(props: DetailsProps) -> Element {
    rsx! { dd { "data-slot": "description-list-details", ..props.attributes, {props.children} } }
}
