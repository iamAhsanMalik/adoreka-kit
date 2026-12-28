//! Semantic breadcrumb navigation primitives (`<nav aria-label="Breadcrumb">`).

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible navigation landmark label.
    #[props(default = "Breadcrumb".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`List`] element.
    pub children: Element,
}

/// Top-level breadcrumb navigation landmark.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        nav {
            aria_label: "{props.aria_label}",
            "data-slot": "breadcrumb",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`Separator`] elements.
    pub children: Element,
}

/// Ordered list container for breadcrumb items (`<ol>`).
#[component]
pub fn List(props: ListProps) -> Element {
    rsx! {
        ol {
            "data-slot": "breadcrumb-list",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Link`], [`Page`], or [`Ellipsis`].
    pub children: Element,
}

/// Individual breadcrumb list entry (`<li>`).
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! {
        li {
            "data-slot": "breadcrumb-item",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Link`].
#[derive(Props, Clone, PartialEq)]
pub struct LinkProps {
    /// Destination URL.
    #[props(default)]
    pub href: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Link text.
    pub children: Element,
}

/// Anchor element pointing to an ancestor route.
#[component]
pub fn Link(props: LinkProps) -> Element {
    let safe_href = crate::core::sanitize::sanitize_href(&props.href);
    rsx! {
        a {
            href: safe_href,
            "data-slot": "breadcrumb-link",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Page`].
#[derive(Props, Clone, PartialEq)]
pub struct PageProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Current page title.
    pub children: Element,
}

/// Current-page terminal entry exposing `aria-current="page"`.
#[component]
pub fn Page(props: PageProps) -> Element {
    rsx! {
        span {
            role: "link",
            aria_disabled: "true",
            aria_current: "page",
            "data-slot": "breadcrumb-page",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom separator glyph (defaults to `"/"`).
    #[props(default)]
    pub children: Option<Element>,
}

/// Decorative delimiter rendered between breadcrumb items (`aria-hidden="true"`).
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    rsx! {
        li {
            role: "presentation",
            aria_hidden: "true",
            "data-slot": "breadcrumb-separator",
            ..props.attributes,
            if let Some(children) = props.children { {children} } else { "/" }
        }
    }
}

/// Props for [`Ellipsis`].
#[derive(Props, Clone, PartialEq)]
pub struct EllipsisProps {
    /// Screen-reader label for collapsed segments.
    #[props(default = "More pages".to_string())]
    pub label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Collapsed-segment indicator with decorative `"..."` and accessible screen-reader label.
#[component]
pub fn Ellipsis(props: EllipsisProps) -> Element {
    rsx! {
        span {
            "data-slot": "breadcrumb-ellipsis",
            ..props.attributes,
            span { role: "presentation", aria_hidden: "true", "..." }
            span {
                style: "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0;",
                "{props.label}"
            }
        }
    }
}
