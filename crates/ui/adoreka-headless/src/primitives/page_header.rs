//! Headless page-header landmark primitive with breadcrumbs, back button, and actions.

use dioxus::prelude::*;

use crate::core::data_flag;
use crate::core::sanitize::sanitize_href;

/// Layout variant emitted via `data-variant` on [`PageHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PageHeaderVariant {
    /// Standard single- or multi-row page header.
    #[default]
    Standard,
    /// Reduced-height compact header.
    Compact,
    /// Prominent hero header for overview pages.
    Hero,
}

impl PageHeaderVariant {
    /// Returns the canonical lowercase variant token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Compact => "compact",
            Self::Hero => "hero",
        }
    }
}

/// Lightweight breadcrumb entry rendered by [`PageHeader`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderBreadcrumb {
    /// Stable identifier passed to `on_breadcrumb_navigate`.
    pub id: String,
    /// Visible breadcrumb label.
    pub label: String,
    /// Optional target href.
    pub href: Option<String>,
}

impl HeaderBreadcrumb {
    /// Creates a new breadcrumb entry.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), href: None }
    }

    /// Attaches an optional URL href.
    #[must_use]
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }
}

/// Props for [`PageHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct PageHeaderProps {
    /// Visual density variant token.
    #[props(default)]
    pub variant: PageHeaderVariant,
    /// Optional main page heading rendered as `<h1>`.
    #[props(default)]
    pub title: Option<String>,
    /// Optional subtitle/description beneath the heading.
    #[props(default)]
    pub description: Option<String>,
    /// Optional breadcrumb trail.
    #[props(default)]
    pub breadcrumbs: Vec<HeaderBreadcrumb>,
    /// Optional badge label next to the title.
    #[props(default)]
    pub badge: Option<String>,
    /// Optional decorative icon element beside the title.
    #[props(default)]
    pub icon: Option<Element>,
    /// Optional center content slot.
    #[props(default)]
    pub center: Option<Element>,
    /// Optional right-aligned action buttons slot.
    #[props(default)]
    pub actions: Option<Element>,
    /// Optional back navigation callback.
    #[props(default)]
    pub on_back: Option<EventHandler<()>>,
    /// Accessible label for the back button.
    #[props(default = "Go back".to_owned())]
    pub back_label: String,
    /// Adds a bottom divider flag (`data-bordered`).
    #[props(default = false)]
    pub bordered: bool,
    /// Marks the header sticky via `data-sticky`.
    #[props(default = false)]
    pub sticky: bool,
    /// Flags mobile-only breadcrumbs via `data-breadcrumbs-mobile-only`.
    #[props(default = true)]
    pub breadcrumbs_mobile_only: bool,
    /// Renders breadcrumbs inline with the title row when `true`.
    #[props(default = false)]
    pub inline_breadcrumbs: bool,
    /// Invoked with the breadcrumb id when a crumb button is clicked.
    #[props(default)]
    pub on_breadcrumb_navigate: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the `<header>` element.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional trailing child content (such as tabs).
    #[props(default)]
    pub children: Element,
}

/// Semantic page header with optional breadcrumbs, back button, heading, badge, and actions.
#[component]
pub fn PageHeader(props: PageHeaderProps) -> Element {
    let crumb_count = props.breadcrumbs.len();

    rsx! {
        header {
            "data-slot": "page-header",
            "data-variant": props.variant.as_str(),
            "data-bordered": data_flag(props.bordered),
            "data-sticky": data_flag(props.sticky),
            "data-inline-breadcrumbs": data_flag(props.inline_breadcrumbs),
            "data-breadcrumbs-mobile-only": data_flag(props.breadcrumbs_mobile_only),
            ..props.attributes,
            if crumb_count > 0 {
                nav {
                    "aria-label": "Breadcrumb",
                    "data-slot": "page-header-breadcrumbs",
                    ol {
                        for (idx, crumb) in props.breadcrumbs.into_iter().enumerate() {
                            {render_breadcrumb_item(crumb, idx + 1 == crumb_count, props.on_breadcrumb_navigate)}
                        }
                    }
                }
            }
            div {
                "data-slot": "page-header-row",
                div {
                    "data-slot": "page-header-leading",
                    if let Some(on_back) = props.on_back {
                        button {
                            r#type: "button",
                            "aria-label": props.back_label,
                            "data-slot": "page-header-back",
                            onclick: move |_| on_back.call(()),
                            "‹"
                        }
                    }
                    if let Some(icon) = props.icon {
                        span { "data-slot": "page-header-icon", aria_hidden: "true", {icon} }
                    }
                    div {
                        "data-slot": "page-header-copy",
                        if let Some(title) = props.title {
                            h1 { "data-slot": "page-header-title", {title} }
                        }
                        if let Some(badge) = props.badge {
                            span { "data-slot": "page-header-badge", {badge} }
                        }
                        if let Some(desc) = props.description {
                            p { "data-slot": "page-header-description", {desc} }
                        }
                    }
                }
                if let Some(center) = props.center {
                    div { "data-slot": "page-header-center", {center} }
                }
                if let Some(actions) = props.actions {
                    div { "data-slot": "page-header-actions", {actions} }
                }
            }
            div { "data-slot": "page-header-children", {props.children} }
        }
    }
}

fn render_breadcrumb_item(
    crumb: HeaderBreadcrumb,
    is_last: bool,
    on_navigate: Option<EventHandler<String>>,
) -> Element {
    let crumb_id = crumb.id;
    let safe_href = (!is_last).then_some(crumb.href).flatten().and_then(|h| sanitize_href(&h));
    rsx! {
        li {
            key: "{crumb_id}",
            if let Some(href) = safe_href {
                if let Some(handler) = on_navigate {
                    a {
                        href: "{href}",
                        onclick: move |evt| {
                            evt.prevent_default();
                            handler.call(crumb_id.clone());
                        },
                        {crumb.label}
                    }
                } else {
                    a { href: "{href}", {crumb.label} }
                }
            } else if let Some(handler) = on_navigate
                && !is_last
            {
                button {
                    r#type: "button",
                    onclick: move |_| handler.call(crumb_id.clone()),
                    {crumb.label}
                }
            } else {
                span {
                    aria_current: is_last.then_some("page"),
                    {crumb.label}
                }
            }
        }
    }
}
