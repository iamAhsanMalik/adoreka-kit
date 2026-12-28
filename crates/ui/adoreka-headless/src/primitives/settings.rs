//! Accessible application settings layout with live search filtering and connected sections.

use std::collections::HashSet;

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{aria_bool, data_flag, use_controlled};

#[derive(Clone, Copy)]
struct SettingsCtx {
    active_section: Memo<String>,
    set_section: Callback<String>,
    search: Signal<String>,
}

#[derive(Clone, Copy)]
struct SectionCtx {
    matched_items: Signal<HashSet<usize>>,
    next_item: CopyValue<usize>,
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
    let is_searching = use_memo(move || !search.read().trim().is_empty());
    rsx! { div { "data-slot": "settings", "data-active-section": "{active_section()}", "data-searching": aria_bool(is_searching()), ..props.attributes, {props.children} } }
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

/// Settings filter input (`type="search"`) connected to [`Section`] and [`Item`] visibility.
#[component]
pub fn Search(props: SearchProps) -> Element {
    let mut ctx = use_context::<SettingsCtx>();
    let val = ctx.search.read().clone();
    rsx! { input { r#type: "search", aria_label: "Search settings", value: "{val}", placeholder: "{props.placeholder}", "data-slot": "settings-search", oninput: move |evt| ctx.search.set(evt.value()), ..props.attributes } }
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
    rsx! { nav { aria_label: "Settings sections", "data-slot": "settings-sidebar", ..props.attributes, {props.children} } }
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
    rsx! { button { r#type: "button", aria_current: active.then_some("page"), aria_pressed: aria_bool(active), "data-slot": "settings-nav-item", "data-active": data_flag(active), onclick: move |_| ctx.set_section.call(id.clone()), ..props.attributes, {props.children} } }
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
    /// Section identifier matched against the active section in [`Root`].
    pub id: String,
    /// Optional searchable keywords matched against [`Search`].
    #[props(default)]
    pub keywords: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Group`] blocks.
    pub children: Element,
}

/// Settings category section connected to active navigation and live search state.
#[component]
pub fn Section(props: SectionProps) -> Element {
    let ctx = try_use_context::<SettingsCtx>();
    let matched_items = use_signal(HashSet::new);
    let next_item = use_hook(|| CopyValue::new(0usize));
    use_context_provider(|| SectionCtx { matched_items, next_item });
    let (active, visible) = ctx.map_or((true, true), |c| {
        let active_id = c.active_section.read();
        let query = c.search.read();
        let q = query.trim().to_ascii_lowercase();
        let is_active = active_id.is_empty() || active_id.as_str() == props.id;
        if q.is_empty() {
            (is_active, is_active)
        } else {
            let id_match = props.id.to_ascii_lowercase().contains(&q);
            let kw_match =
                props.keywords.as_deref().is_some_and(|k| k.to_ascii_lowercase().contains(&q));
            (is_active, id_match || kw_match || !matched_items.read().is_empty())
        }
    });
    rsx! { section { id: "{props.id}", hidden: !visible, "data-slot": "settings-section", "data-active": data_flag(active), "data-hidden": data_flag(!visible), ..props.attributes, {props.children} } }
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
    /// Optional searchable keywords matched against [`Search`].
    #[props(default)]
    pub keywords: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title, description, and control slots.
    pub children: Element,
}

fn use_section_item_match(
    ctx: Option<SettingsCtx>,
    sec: Option<SectionCtx>,
    keywords: Option<String>,
) {
    let key = use_hook(|| {
        sec.map(|mut s| {
            let k = *s.next_item.peek();
            s.next_item.set(k + 1);
            k
        })
    });
    use_effect(use_reactive!(|(keywords,)| {
        let (Some(c), Some(mut s), Some(k)) = (ctx, sec, key) else { return };
        let q = c.search.read().trim().to_ascii_lowercase();
        let hit = !q.is_empty()
            && keywords.as_deref().is_some_and(|kw| kw.to_ascii_lowercase().contains(&q));
        if hit != s.matched_items.peek().contains(&k) {
            let mut set = s.matched_items.write();
            let _ = if hit { set.insert(k) } else { set.remove(&k) };
        }
    }));
    use_drop(move || {
        if let (Some(mut s), Some(k)) = (sec, key)
            && let Ok(mut set) = s.matched_items.try_write()
        {
            set.remove(&k);
        }
    });
}

/// Single preference row filtered by [`Search`] when `keywords` is provided.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let ctx = try_use_context::<SettingsCtx>();
    let sec = try_use_context::<SectionCtx>();
    let visible = ctx.is_none_or(|c| {
        let q = c.search.read().trim().to_ascii_lowercase();
        q.is_empty()
            || props.keywords.as_deref().is_none_or(|k| k.to_ascii_lowercase().contains(&q))
    });
    use_section_item_match(ctx, sec, props.keywords);
    rsx! { div { hidden: !visible, "data-slot": "settings-item", "data-hidden": data_flag(!visible), ..props.attributes, {props.children} } }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_without_keywords_is_hidden_when_search_does_not_match_id() {
        #[component]
        fn Harness() -> Element {
            let active_section = use_memo(|| "general".to_string());
            let set_section = Callback::new(|_| {});
            let search = use_signal(|| "theme".to_string());
            use_context_provider(|| SettingsCtx { active_section, set_section, search });
            rsx! {
                Content {
                    Section { id: "general".to_string(), keywords: Some("theme dark".to_string()), "Gen" }
                    Section { id: "alerts".to_string(), "Alerts" }
                    Section { id: "theme-sync".to_string(), "Sync" }
                }
            }
        }

        let html = dioxus_ssr::render_element(rsx! { Harness {} });
        assert!(html.contains("id=\"general\"") && html.contains("data-active=\"\""));
        assert!(html.contains("id=\"theme-sync\""));
        let alerts_idx = html.find("id=\"alerts\"").expect("alerts section present");
        let alerts_slice = &html[alerts_idx.saturating_sub(20)..(alerts_idx + 120).min(html.len())];
        assert!(alerts_slice.contains("data-hidden=\"\""));
    }

    #[test]
    fn section_stays_visible_when_child_item_matches_search() {
        #[component]
        fn Harness() -> Element {
            let active_section = use_memo(|| "audio".to_string());
            let search = use_signal(|| "contrast".to_string());
            use_context_provider(|| SettingsCtx {
                active_section,
                set_section: Callback::new(|_| {}),
                search,
            });
            rsx! {
                Content {
                    Section { id: "display".to_string(), Group { Item { keywords: Some("contrast theme".to_string()), "Contrast" } } }
                    Section { id: "audio".to_string(), Group { Item { keywords: Some("volume gain".to_string()), "Volume" } } }
                }
            }
        }
        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_in_place();
        for _ in 0..3 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        let tag = |id: &str| {
            html.split_once(&format!("id=\"{id}\""))
                .and_then(|(_, r)| r.split_once('>').map(|(t, _)| t))
                .unwrap_or("")
        };
        assert!(!tag("display").contains("data-hidden=\"\""), "child match keeps section visible");
        assert!(tag("audio").contains("data-hidden=\"\""), "non-matching section hides");
    }
}
