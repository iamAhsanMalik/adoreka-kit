//! Accessible application settings layout and section primitives.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled};

#[derive(Clone, Copy)]
struct SettingsCtx {
    active_section: Memo<String>,
    set_section: Callback<String>,
    search: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active section identifier.
    pub section: ReadSignal<Option<String>>,
    /// Default active section when uncontrolled.
    #[props(default)]
    pub default_section: String,
    /// Callback fired when section changes.
    #[props(default)]
    pub on_section_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child sidebar and content slots.
    pub children: Element,
}

/// Top-level settings shell container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (active_section, set_section) =
        use_controlled(props.section, props.default_section, props.on_section_change);
    let search = use_signal(String::new);
    use_context_provider(|| SettingsCtx { active_section, set_section, search });
    rsx! { div { "data-slot": "settings", ..props.attributes, {props.children} } }
}

/// Props for [`Search`].
#[derive(Props, Clone, PartialEq)]
pub struct SearchProps {
    /// Placeholder text.
    #[props(default = "Search settings...".to_string())]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Settings filter input (`type="search"`).
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx = use_context::<SettingsCtx>();
    let val = ctx.search.read().clone();
    rsx! {
        input {
            r#type: "search",
            aria_label: "Search settings",
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "settings-search",
            oninput: move |evt| ctx.search.set(evt.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`Sidebar`].
#[derive(Props, Clone, PartialEq)]
pub struct SidebarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`NavItem`] buttons.
    pub children: Element,
}

/// Settings category navigation landmark (`<nav>`).
#[component]
pub fn Sidebar(props: SidebarProps) -> Element {
    rsx! {
        nav {
            aria_label: "Settings sections",
            "data-slot": "settings-sidebar",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`NavItem`].
#[derive(Props, Clone, PartialEq)]
pub struct NavItemProps {
    /// Target section identifier.
    pub section_id: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Nav item label.
    pub children: Element,
}

/// Button switching the active settings [`Section`].
#[component]
pub fn NavItem(props: NavItemProps) -> Element {
    let ctx = use_context::<SettingsCtx>();
    let active = ctx.active_section.read().as_str() == props.section_id;
    let id = props.section_id.clone();
    rsx! {
        button {
            r#type: "button",
            aria_current: active.then_some("page"),
            aria_pressed: aria_bool(active),
            "data-slot": "settings-nav-item",
            "data-active": data_flag(active),
            onclick: move |_| ctx.set_section.call(id.clone()),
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
    /// Child [`Section`] panels.
    pub children: Element,
}

/// Main settings content column.
#[component]
pub fn Content(props: ContentProps) -> Element {
    rsx! { div { "data-slot": "settings-content", ..props.attributes, {props.children} } }
}

/// Props for [`Section`].
#[derive(Props, Clone, PartialEq)]
pub struct SectionProps {
    /// Section identifier.
    pub id: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`] blocks.
    pub children: Element,
}

/// Settings category section.
#[component]
pub fn Section(props: SectionProps) -> Element {
    rsx! { section { id: "{props.id}", "data-slot": "settings-section", ..props.attributes, {props.children} } }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] rows.
    pub children: Element,
}

/// Visual/semantic group of related preference rows.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! { div { role: "group", "data-slot": "settings-group", ..props.attributes, {props.children} } }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title, description, and control slots.
    pub children: Element,
}

/// Single preference row.
#[component]
pub fn Item(props: ItemProps) -> Element {
    rsx! { div { "data-slot": "settings-item", ..props.attributes, {props.children} } }
}

/// Props for [`ItemTitle`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemTitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Setting title.
    pub children: Element,
}

/// Setting row title.
#[component]
pub fn ItemTitle(props: ItemTitleProps) -> Element {
    rsx! { div { "data-slot": "settings-item-title", ..props.attributes, {props.children} } }
}

/// Props for [`ItemDescription`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemDescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting copy.
    pub children: Element,
}

/// Setting row helper description.
#[component]
pub fn ItemDescription(props: ItemDescriptionProps) -> Element {
    rsx! { div { "data-slot": "settings-item-description", ..props.attributes, {props.children} } }
}

/// Props for [`ItemControl`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemControlProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Interactive control widget.
    pub children: Element,
}

/// Trailing interactive control slot inside [`Item`].
#[component]
pub fn ItemControl(props: ItemControlProps) -> Element {
    rsx! { div { "data-slot": "settings-item-control", ..props.attributes, {props.children} } }
}
