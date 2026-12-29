//! Accessible numbered pagination primitives (`<nav aria-label="Pagination">`) with pure-Rust
//! ellipsis window calculation.

use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled};

/// Reactive pagination state shared by [`Root`] with descendant controls.
#[derive(Clone, Copy)]
pub struct PaginationContext {
    /// Current one-based page number.
    pub page: Memo<usize>,
    /// Optional total number of pages.
    pub total_pages: ReadSignal<Option<usize>>,
    /// Requests navigation to a one-based page number.
    pub on_page_change: Callback<usize>,
}

/// Returns the enclosing [`PaginationContext`] when rendered inside [`Root`].
#[must_use]
pub fn use_pagination() -> Option<PaginationContext> {
    try_use_context::<PaginationContext>()
}

/// Token returned by [`pagination_pages`] representing a page number or collapsed gap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginationToken {
    /// One-based page index.
    Page(usize),
    /// Collapsed range indicator (`…`).
    Ellipsis,
}

/// Computes compact page numbers with ellipses around `current` (1-based) within `1..=total`.
#[must_use]
pub fn pagination_pages(
    current: usize,
    total: usize,
    sibling_count: usize,
) -> Vec<PaginationToken> {
    if total == 0 {
        return Vec::new();
    }
    let cur = current.clamp(1, total);
    let max_inline = sibling_count.saturating_mul(2).saturating_add(5);
    if total <= max_inline {
        return (1..=total).map(PaginationToken::Page).collect();
    }

    let left = cur.saturating_sub(sibling_count).max(2);
    let right = cur.saturating_add(sibling_count).min(total - 1);
    let mut out = Vec::with_capacity(max_inline);
    out.push(PaginationToken::Page(1));
    if left > 3 {
        out.push(PaginationToken::Ellipsis);
    } else if left == 3 {
        out.push(PaginationToken::Page(2));
    }
    for p in left..=right {
        out.push(PaginationToken::Page(p));
    }
    if right.saturating_add(2) < total {
        out.push(PaginationToken::Ellipsis);
    } else if right.saturating_add(2) == total {
        out.push(PaginationToken::Page(total.saturating_sub(1)));
    }
    out.push(PaginationToken::Page(total));
    out
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Accessible navigation landmark label.
    #[props(default = "Pagination".to_string())]
    pub aria_label: String,
    /// Optional controlled current one-based page number.
    #[props(default)]
    pub page: ReadSignal<Option<usize>>,
    /// Optional total number of pages.
    #[props(default)]
    pub total_pages: ReadSignal<Option<usize>>,
    /// Callback invoked when a page change is requested via [`PaginationContext`].
    #[props(default)]
    pub on_page_change: Callback<usize>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Content`] element.
    pub children: Element,
}

/// Top-level pagination navigation landmark (`<nav>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let (raw_page, on_page_change) = use_controlled(props.page, 1usize, props.on_page_change);
    let page = use_memo(move || {
        let cur = raw_page().max(1);
        match (props.total_pages)() {
            Some(total) if total > 0 => cur.min(total),
            _ => cur,
        }
    });
    use_context_provider(|| PaginationContext {
        page,
        total_pages: props.total_pages,
        on_page_change,
    });
    rsx! {
        nav {
            aria_label: "{props.aria_label}",
            "data-slot": "pagination",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] elements.
    pub children: Element,
}

/// Ordered horizontal list of pagination items (`<ul>`).
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! { ul { "data-slot": "pagination-content", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Link, button, or ellipsis content.
    pub children: Element,
}

/// List item wrapper (`<li>`) for a single pagination control.
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! { li { "data-slot": "pagination-item", ..props.attributes, {props.children} } }
}

/// Props for [`Link`].
#[derive(Props, Clone, PartialEq)]
pub struct LinkProps {
    /// Optional target URL; renders `<a>` when set and `<button type="button">` otherwise.
    #[props(default)]
    pub href: Option<String>,
    /// Optional one-based page number wired to [`PaginationContext`] when inside [`Root`].
    #[props(default)]
    pub page: Option<usize>,
    /// Marks the active page with `aria-current="page"`.
    #[props(default = false)]
    pub active: bool,
    /// Disables interaction.
    #[props(default = false)]
    pub disabled: bool,
    /// Optional activation handler.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Label or page number.
    pub children: Element,
}

/// Page link or button (`aria-current="page"` when active).
#[component]
pub fn Link(props: LinkProps) -> Element {
    let ctx = try_use_context::<PaginationContext>();
    let is_active =
        props.active || props.page.is_some_and(|p| ctx.is_some_and(|c| (c.page)() == p));
    let activate = move || {
        if !props.disabled {
            if let (Some(c), Some(p)) = (ctx, props.page) {
                c.on_page_change.call(p);
            }
            props.on_select.call(());
        }
    };
    if let Some(href) = props.href {
        let safe_href =
            (!props.disabled).then(|| crate::core::sanitize::sanitize_href(&href)).flatten();
        let needs_link_role = safe_href.is_none();
        rsx! {
            a {
                href: safe_href,
                role: needs_link_role.then_some("link"),
                tabindex: props.disabled.then_some("-1"),
                aria_current: is_active.then_some("page"),
                aria_disabled: props.disabled.then_some("true"),
                "data-slot": "pagination-link",
                "data-active": data_flag(is_active),
                "data-disabled": data_flag(props.disabled),
                onclick: move |_| activate(),
                ..props.attributes,
                {props.children}
            }
        }
    } else {
        rsx! {
            button {
                r#type: "button",
                disabled: props.disabled,
                aria_current: is_active.then_some("page"),
                "data-slot": "pagination-link",
                "data-active": data_flag(is_active),
                "data-disabled": data_flag(props.disabled),
                onclick: move |_| activate(),
                ..props.attributes,
                {props.children}
            }
        }
    }
}

/// Props for [`Previous`] and [`Next`].
#[derive(Props, Clone, PartialEq)]
pub struct NavButtonProps {
    /// Disables navigation at boundary pages.
    #[props(default = false)]
    pub disabled: bool,
    /// Click callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional custom label.
    #[props(default)]
    pub children: Option<Element>,
}

/// Previous-page button.
#[component]
pub fn Previous(props: NavButtonProps) -> Element {
    let ctx = try_use_context::<PaginationContext>();
    let is_disabled =
        props.disabled || ctx.is_some_and(|c| (c.total_pages)().is_some() && (c.page)() <= 1);
    let has_children = props.children.is_some();
    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_label: (!has_children).then_some("Go to previous page"),
            "data-slot": "pagination-previous",
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| {
                if is_disabled { return; }
                if let Some(c) = ctx { c.on_page_change.call((c.page)().saturating_sub(1).max(1)); }
                props.on_select.call(());
            },
            ..props.attributes,
            if let Some(children) = props.children { {children} } else { "Previous" }
        }
    }
}

/// Next-page button.
#[component]
pub fn Next(props: NavButtonProps) -> Element {
    let ctx = try_use_context::<PaginationContext>();
    let is_disabled =
        props.disabled || ctx.is_some_and(|c| (c.total_pages)().is_some_and(|t| (c.page)() >= t));
    let has_children = props.children.is_some();
    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_label: (!has_children).then_some("Go to next page"),
            "data-slot": "pagination-next",
            "data-disabled": data_flag(is_disabled),
            onclick: move |_| {
                if is_disabled { return; }
                if let Some(c) = ctx {
                    let raw = (c.page)().saturating_add(1);
                    c.on_page_change.call((c.total_pages)().map_or(raw, |t| raw.min(t.max(1))));
                }
                props.on_select.call(());
            },
            ..props.attributes,
            if let Some(children) = props.children { {children} } else { "Next" }
        }
    }
}

/// Props for [`Ellipsis`].
#[derive(Props, Clone, PartialEq)]
pub struct EllipsisProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative collapsed-page indicator (`aria-hidden="true"`).
#[component]
pub fn Ellipsis(props: EllipsisProps) -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            "data-slot": "pagination-ellipsis",
            ..props.attributes,
            "…"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_compact_ellipsis_windows() {
        assert_eq!(pagination_pages(1, 0, 1), vec![]);
        assert_eq!(
            pagination_pages(3, 5, 1),
            vec![
                PaginationToken::Page(1),
                PaginationToken::Page(2),
                PaginationToken::Page(3),
                PaginationToken::Page(4),
                PaginationToken::Page(5),
            ]
        );
        assert_eq!(
            pagination_pages(5, 10, 1),
            vec![
                PaginationToken::Page(1),
                PaginationToken::Ellipsis,
                PaginationToken::Page(4),
                PaginationToken::Page(5),
                PaginationToken::Page(6),
                PaginationToken::Ellipsis,
                PaginationToken::Page(10),
            ]
        );
    }
}
