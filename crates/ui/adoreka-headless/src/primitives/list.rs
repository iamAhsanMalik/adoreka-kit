//! Searchable, sectioned list primitives (`role="list"`, `role="listitem"`).

use dioxus::prelude::*;

use crate::core::use_controlled;

/// Returns `true` when `haystack` matches `query` case-insensitively.
pub fn matches_list_query(query: &str, haystack: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    q.is_empty() || haystack.to_ascii_lowercase().contains(&q)
}

#[derive(Clone, Copy)]
struct ListCtx {
    query: Memo<String>,
    set_query: Callback<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled filter query.
    pub query: ReadSignal<Option<String>>,
    /// Default filter query when uncontrolled.
    #[props(default)]
    pub default_query: String,
    /// Callback invoked when the filter query changes.
    #[props(default)]
    pub on_query_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Search`], [`Content`], and [`Empty`] elements.
    pub children: Element,
}

/// Top-level searchable list container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (query, set_query) =
        use_controlled(props.query, props.default_query, props.on_query_change);
    use_context_provider(|| ListCtx { query, set_query });
    rsx! { div { "data-slot": "list", ..props.attributes, {props.children} } }
}

/// Props for [`Search`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Placeholder text.
    #[props(default = "Filter items...".to_string())]
    pub placeholder: String,
    /// Accessible input label.
    #[props(default = "Filter list".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Search input filtering the enclosing list (`type="search"`).
#[component]
pub fn Search(props: SearchProps) -> Element {
    let ctx = use_context::<ListCtx>();
    let val = ctx.query.read().clone();
    rsx! {
        input {
            r#type: "search",
            aria_label: "{props.aria_label}",
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "list-search",
            oninput: move |evt| ctx.set_query.call(evt.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Section`] or [`Item`] elements.
    pub children: Element,
}

/// List body wrapper (`role="list"`).
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! { div { role: "list", "data-slot": "list-content", ..props.attributes, {props.children} } }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Section header, items, and footer.
    pub children: Element,
}

/// Logical list section (`role="group"`).
#[component]
pub fn Section(props: SectionProps) -> Element {
    rsx! { section { role: "group", "data-slot": "list-section", ..props.attributes, {props.children} } }
}

/// Props for [`SectionHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionHeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Section title text.
    pub children: Element,
}

/// Heading for a [`Section`].
#[component]
pub fn SectionHeader(props: SectionHeaderProps) -> Element {
    rsx! { div { "data-slot": "list-section-header", ..props.attributes, {props.children} } }
}

/// Props for [`SectionFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionFooterProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Footer caption text.
    pub children: Element,
}

/// Footer summary for a [`Section`].
#[component]
pub fn SectionFooter(props: SectionFooterProps) -> Element {
    rsx! { div { "data-slot": "list-section-footer", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Searchable text used when filtering against [`Root`]'s query.
    #[props(default)]
    pub filter_text: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Item body content.
    pub children: Element,
}

/// Filterable list entry (`role="listitem"`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = use_context::<ListCtx>();
    if let Some(haystack) = &props.filter_text
        && !matches_list_query(&ctx.query.read(), haystack)
    {
        return rsx! {};
    }
    rsx! { div { role: "listitem", "data-slot": "list-item", ..props.attributes, {props.children} } }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Empty-state placeholder when zero list items match.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! { div { "data-slot": "list-empty", ..props.attributes, {props.children} } }
}
