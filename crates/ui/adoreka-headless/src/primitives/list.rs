//! Searchable, sectioned list primitives.

use std::collections::HashSet;

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{merge_attributes, use_controlled, use_unique_id};

/// Returns `true` when `haystack` matches `query` case-insensitively.
pub fn matches_list_query(query: &str, haystack: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || haystack.to_lowercase().contains(&q)
}

#[derive(Clone, Copy)]
struct ListCtx {
    query: Memo<String>,
    set_query: Callback<String>,
    matched_items: Signal<HashSet<String>>,
    sections: Signal<HashSet<String>>,
}

impl ListCtx {
    fn content_is_list(self) -> bool {
        self.sections.read().is_empty() && !self.matched_items.read().is_empty()
    }
}

#[derive(Clone, Copy)]
struct SectionCtx {
    matched_items: Signal<HashSet<String>>,
    header_id: Signal<String>,
    header_mounted: Signal<HashSet<String>>,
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
    let matched_items = use_signal(HashSet::new);
    let sections = use_signal(HashSet::new);
    use_context_provider(|| ListCtx { query, set_query, matched_items, sections });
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

/// List body wrapper containing [`Section`] or [`Item`] elements.
#[component]
pub fn Content(props: ContentProps) -> Element {
    let ctx = use_context::<ListCtx>();
    let role = ctx.content_is_list().then_some("list");
    rsx! { div { role, "data-slot": "list-content", ..props.attributes, {props.children} } }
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
    let mut list = use_context::<ListCtx>();
    let sec_id = use_unique_id();
    let header_id = use_unique_id();
    let header_mounted = use_signal(HashSet::new);
    let matched_items = use_signal(HashSet::new);
    use_effect(move || {
        let id = sec_id.peek().clone();
        sync_match_set(list.sections, &id, true);
    });
    use_drop(move || {
        if let Ok(id) = sec_id.try_peek()
            && let Ok(mut set) = list.sections.try_write()
        {
            set.remove(id.as_str());
        }
    });
    use_context_provider(|| SectionCtx { matched_items, header_id, header_mounted });
    let has_query = !list.query.read().trim().is_empty();
    let is_empty = has_query && matched_items.read().is_empty();
    let labelledby = (!header_mounted.read().is_empty()).then(|| header_id.read().clone());
    rsx! {
        section {
            role: "group",
            aria_labelledby: labelledby,
            hidden: is_empty,
            "data-slot": "list-section",
            ..props.attributes,
            {props.children}
        }
    }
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
    let sec = try_use_context::<SectionCtx>();
    let fallback_id = use_unique_id();
    let header_id = sec.map_or(fallback_id, |s| s.header_id);
    use_sync_explicit_id(header_id, &props.attributes);
    let token = use_unique_id();
    use_effect(move || {
        if let Some(s) = sec {
            let id = token.peek().clone();
            sync_match_set(s.header_mounted, &id, true);
        }
    });
    use_drop(move || {
        if let Some(mut s) = sec
            && let Ok(id) = token.try_peek()
            && let Ok(mut set) = s.header_mounted.try_write()
        {
            set.remove(id.as_str());
        }
    });
    let merged = if sec.is_some() {
        merge_attributes(vec![
            vec![Attribute::new("id", header_id.cloned(), None, false)],
            props.attributes,
        ])
    } else {
        props.attributes
    };
    rsx! { div { "data-slot": "list-section-header", ..merged, {props.children} } }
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

/// Filterable list entry.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<ListCtx>();
    let section = try_use_context::<SectionCtx>();
    let item_id = use_unique_id();
    let is_match = props
        .filter_text
        .as_deref()
        .is_none_or(|haystack| matches_list_query(&ctx.query.read(), haystack));

    use_effect(use_reactive!(|(is_match,)| {
        let id = item_id.peek().clone();
        sync_match_set(ctx.matched_items, &id, is_match);
        if let Some(sec) = section {
            sync_match_set(sec.matched_items, &id, is_match);
        }
    }));
    use_drop(move || {
        let Some(id) = item_id.try_peek().ok().map(|g| g.clone()) else {
            return;
        };
        if let Ok(mut set) = ctx.matched_items.try_write() {
            set.remove(&id);
        }
        if let Some(mut sec) = section
            && let Ok(mut set) = sec.matched_items.try_write()
        {
            set.remove(&id);
        }
    });

    if !is_match {
        return rsx! {};
    }
    let role = (section.is_none() && ctx.content_is_list()).then_some("listitem");
    rsx! { div { role, "data-slot": "list-item", ..props.attributes, {props.children} } }
}

fn sync_match_set(mut set_sig: Signal<HashSet<String>>, id: &str, matched: bool) {
    let contains = set_sig.peek().contains(id);
    if matched && !contains {
        set_sig.write().insert(id.to_owned());
    } else if !matched && contains {
        set_sig.write().remove(id);
    }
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
    let ctx = use_context::<ListCtx>();
    if !ctx.matched_items.read().is_empty() {
        return rsx! {};
    }
    rsx! { div { role: "status", "data-slot": "list-empty", ..props.attributes, {props.children} } }
}
