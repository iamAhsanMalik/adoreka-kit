//! Flagship interactive `search_field` variant showcase covering every placement and style.

use adoreka_kit::ui::search_field::{self, FilterPosition, IconPosition, ScopeStyle};
use dioxus::prelude::*;

const SAMPLE_ITEMS: &[(&str, &str)] = &[
    ("Components", "Button"),
    ("Components", "Data Grid"),
    ("Components", "Search Field"),
    ("Charts", "Candlestick"),
    ("Charts", "WorldMap 3D"),
];

pub fn render_search_field(_s: bool) -> Element {
    rsx! { SearchFieldShowcase {} }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IconPlacement {
    None,
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterPlacement {
    None,
    Start,
    End,
}

#[component]
fn SearchFieldShowcase() -> Element {
    let mut icon_pos = use_signal(|| IconPlacement::Start);
    let mut filter_pos = use_signal(|| FilterPlacement::Start);
    let mut scope_style = use_signal(|| ScopeStyle::Inline);
    let mut loading = use_signal(|| false);
    let mut show_dropdown = use_signal(|| false);
    let mut live_query = use_signal(String::new);
    let mut active_scope = use_signal(|| "All".to_owned());

    let cur_icon = *icon_pos.read();
    let cur_filter = *filter_pos.read();
    let cur_style = *scope_style.read();
    let is_loading = *loading.read();
    let dropdown_open = *show_dropdown.read();
    let q = live_query.read().clone();
    let scope = active_scope.read().clone();

    let icon_enum = match cur_icon {
        IconPlacement::End => IconPosition::End,
        IconPlacement::None | IconPlacement::Start => IconPosition::Start,
    };
    let filter_enum = match cur_filter {
        FilterPlacement::End => FilterPosition::End,
        FilterPlacement::None | FilterPlacement::Start => FilterPosition::Start,
    };

    let q_lower = q.to_lowercase();
    let filtered: Vec<(&str, &str)> = SAMPLE_ITEMS
        .iter()
        .copied()
        .filter(|(grp, name)| {
            (scope == "All" || *grp == scope)
                && (q_lower.is_empty() || name.to_lowercase().contains(&q_lower))
        })
        .collect();

    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1.5rem;",
            div { style: "display: flex; flex-direction: column; gap: 0.75rem; padding: 1rem; border: 1px solid var(--kit-border); border-radius: 8px;",
                strong { style: "font-size: 0.875rem;", "Live Configurator (All Combinations)" }
                div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; font-size: 0.75rem;",
                    ToggleRow { label: "Icon",
                        ChipBtn { active: cur_icon == IconPlacement::None, label: "None", onclick: move |()| icon_pos.set(IconPlacement::None) }
                        ChipBtn { active: cur_icon == IconPlacement::Start, label: "Left", onclick: move |()| icon_pos.set(IconPlacement::Start) }
                        ChipBtn { active: cur_icon == IconPlacement::End, label: "Right", onclick: move |()| icon_pos.set(IconPlacement::End) }
                    }
                    ToggleRow { label: "Filter",
                        ChipBtn { active: cur_filter == FilterPlacement::None, label: "None", onclick: move |()| filter_pos.set(FilterPlacement::None) }
                        ChipBtn { active: cur_filter == FilterPlacement::Start, label: "Left", onclick: move |()| filter_pos.set(FilterPlacement::Start) }
                        ChipBtn { active: cur_filter == FilterPlacement::End, label: "Right", onclick: move |()| filter_pos.set(FilterPlacement::End) }
                    }
                    ToggleRow { label: "Scope Style",
                        ChipBtn { active: cur_style == ScopeStyle::Inline, label: "Inline", onclick: move |()| scope_style.set(ScopeStyle::Inline) }
                        ChipBtn { active: cur_style == ScopeStyle::Attached, label: "Attached", onclick: move |()| scope_style.set(ScopeStyle::Attached) }
                    }
                    ToggleRow { label: "State",
                        ChipBtn { active: is_loading, label: "Spinner", onclick: move |()| loading.set(!is_loading) }
                        ChipBtn { active: dropdown_open, label: "Dropdown", onclick: move |()| show_dropdown.set(!dropdown_open) }
                    }
                }
                search_field::Root {
                    value: Some(q.clone()),
                    icon_position: icon_enum,
                    filter_position: filter_enum,
                    scope_style: cur_style,
                    on_value_change: move |v: String| live_query.set(v),
                    search_field::Control {
                        if cur_filter == FilterPlacement::Start {
                            ScopeSelector { active_scope, on_change: move |v| active_scope.set(v) }
                        }
                        if cur_icon == IconPlacement::Start {
                            SearchIcon {}
                        }
                        search_field::Input { aria_label: "Interactive search", placeholder: "Search docs, charts, or UI…" }
                        if is_loading {
                            search_field::Spinner { label: "Searching" }
                        }
                        if !q.is_empty() {
                            search_field::Clear { "×" }
                        }
                        if cur_icon == IconPlacement::End {
                            SearchIcon {}
                        }
                        search_field::Shortcut { "⌘K" }
                        if cur_filter == FilterPlacement::End {
                            ScopeSelector { active_scope, on_change: move |v| active_scope.set(v) }
                        }
                    }
                    if dropdown_open || !q.is_empty() {
                        search_field::Dropdown {
                            if filtered.is_empty() {
                                search_field::Empty { "No results matching \"{q}\" in {scope}." }
                            } else {
                                for grp in ["Components", "Charts"] {
                                    {
                                        let items: Vec<&str> = filtered.iter().filter(|(g, _)| *g == grp).map(|(_, n)| *n).collect();
                                        rsx! {
                                            if !items.is_empty() {
                                                search_field::Group { key: "{grp}",
                                                    search_field::GroupLabel { "{grp}" }
                                                    for item in items {
                                                        search_field::Option { key: "{item}", value: item.to_owned(), "{item}" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 1rem;",
                VariantCard { title: "1. Plain (No Icon, No Filter)",
                    search_field::Root { value: None,
                        search_field::Control {
                            search_field::Input { aria_label: "Plain search", placeholder: "Plain search box…" }
                        }
                    }
                }
                VariantCard { title: "2. Search Icon Left (IconPosition::Start)",
                    search_field::Root { value: None, icon_position: IconPosition::Start,
                        search_field::Control {
                            SearchIcon {}
                            search_field::Input { aria_label: "Icon left search", placeholder: "Search…" }
                            search_field::Shortcut { "⌘K" }
                        }
                    }
                }
                VariantCard { title: "3. Search Icon Right (IconPosition::End)",
                    search_field::Root { value: None, icon_position: IconPosition::End,
                        search_field::Control {
                            search_field::Input { aria_label: "Icon right search", placeholder: "Search…" }
                            SearchIcon {}
                        }
                    }
                }
                VariantCard { title: "4. Filter Left · Inline",
                    search_field::Root { value: None, filter_position: FilterPosition::Start, scope_style: ScopeStyle::Inline,
                        search_field::Control {
                            search_field::Scope { "Docs" }
                            SearchIcon {}
                            search_field::Input { aria_label: "Inline filter left", placeholder: "Search docs…" }
                        }
                    }
                }
                VariantCard { title: "5. Filter Right · Inline",
                    search_field::Root { value: None, filter_position: FilterPosition::End, scope_style: ScopeStyle::Inline,
                        search_field::Control {
                            SearchIcon {}
                            search_field::Input { aria_label: "Inline filter right", placeholder: "Search…" }
                            search_field::Scope { "Charts" }
                        }
                    }
                }
                VariantCard { title: "6. Filter Left · Attached",
                    search_field::Root { value: None, filter_position: FilterPosition::Start, scope_style: ScopeStyle::Attached,
                        search_field::Control {
                            search_field::Scope { "Scope ▾" }
                            search_field::Input { aria_label: "Attached filter left", placeholder: "Search all…" }
                        }
                    }
                }
                VariantCard { title: "7. Filter Right · Attached",
                    search_field::Root { value: None, filter_position: FilterPosition::End, scope_style: ScopeStyle::Attached,
                        search_field::Control {
                            search_field::Input { aria_label: "Attached filter right", placeholder: "Search all…" }
                            search_field::Scope { "Filter ▾" }
                        }
                    }
                }
                VariantCard { title: "8. With Spinner & Disabled",
                    div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
                        search_field::Root { value: None,
                            search_field::Control {
                                SearchIcon {}
                                search_field::Input { aria_label: "Loading search", placeholder: "Indexing 105 primitives…" }
                                search_field::Spinner { label: "Indexing" }
                            }
                        }
                        search_field::Root { value: None, disabled: true,
                            search_field::Control {
                                SearchIcon {}
                                search_field::Input { aria_label: "Disabled search", placeholder: "Disabled search…" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ScopeSelector(active_scope: Signal<String>, on_change: EventHandler<String>) -> Element {
    let cur = active_scope.read().clone();
    let next = match cur.as_str() {
        "All" => "Components",
        "Components" => "Charts",
        _ => "All",
    };
    rsx! {
        search_field::ScopeCombobox {
            button {
                r#type: "button",
                aria_label: "Cycle search scope: {cur}",
                style: "background: transparent; border: none; color: inherit; font: inherit; cursor: pointer; min-height: 2rem; padding: 0 0.25rem;",
                onclick: move |_| on_change.call(next.to_owned()),
                "{cur} ▾"
            }
        }
    }
}

#[component]
fn SearchIcon() -> Element {
    rsx! {
        svg {
            width: "14",
            height: "14",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            "aria-hidden": "true",
            style: "flex-shrink: 0; opacity: 0.7;",
            circle { cx: "11", cy: "11", r: "8" }
            path { d: "m21 21-4.3-4.3" }
        }
    }
}

#[component]
fn VariantCard(title: &'static str, children: Element) -> Element {
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem; padding: 0.75rem; border: 1px solid var(--kit-border); border-radius: 8px;",
            span { style: "font-size: 0.75rem; font-weight: 600; color: var(--kit-fg-secondary);", "{title}" }
            {children}
        }
    }
}

#[component]
fn ToggleRow(label: &'static str, children: Element) -> Element {
    rsx! {
        div { style: "display: inline-flex; align-items: center; gap: 0.25rem;",
            span { style: "color: var(--kit-fg-muted); margin-right: 0.125rem;", "{label}:" }
            {children}
        }
    }
}

#[component]
fn ChipBtn(active: bool, label: &'static str, onclick: EventHandler<()>) -> Element {
    let bg = if active { "var(--kit-accent)" } else { "var(--kit-surface-subtle)" };
    let fg = if active { "var(--kit-on-accent)" } else { "var(--kit-fg)" };
    rsx! {
        button {
            r#type: "button",
            aria_pressed: if active { "true" } else { "false" },
            style: "min-height: 2rem; min-width: 2rem; padding: 0.25rem 0.625rem; border: 1px solid var(--kit-border); border-radius: 6px; background: {bg}; color: {fg}; font-size: 0.75rem; font-weight: 500; cursor: pointer;",
            onclick: move |_| onclick.call(()),
            "{label}"
        }
    }
}
