//! Individual tab button component for `primitives::tabs`.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{
    TabsChangeReason, TabsContext, data_attrs, resolve_adjacent_enabled_index,
    resolve_edge_enabled_index,
};
use crate::core::Orientation;
use crate::core::events::push_flag_attr;
use crate::core::{aria_bool, merge_attributes};

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Unique value identifying this tab and its associated [`super::Panel`].
    #[props(into)]
    pub value: String,
    /// Optional explicit positional index for roving focus order.
    #[props(default)]
    pub index: Option<usize>,
    /// Disables this tab independently of the root.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes forwarded to the tab button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab button label content.
    pub children: Element,
}

fn build_tab_attrs(
    tab_id: String,
    panel_id: String,
    is_selected: bool,
    is_disabled: bool,
    tab_index: &'static str,
    orientation: Orientation,
    extra: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut own = vec![
        Attribute::new("id", tab_id, None, false),
        Attribute::new("role", "tab", None, false),
        Attribute::new("aria-selected", aria_bool(is_selected), None, false),
        Attribute::new("aria-controls", panel_id, None, false),
        Attribute::new("tabindex", tab_index, None, false),
        Attribute::new("data-slot", "tabs-tab", None, false),
        Attribute::new("data-state", if is_selected { "active" } else { "inactive" }, None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation.as_str(), None, false),
    ];
    push_flag_attr(&mut own, data_attrs::ACTIVE, is_selected);
    push_flag_attr(&mut own, data_attrs::SELECTED, is_selected);
    push_flag_attr(&mut own, data_attrs::DISABLED, is_disabled);
    if is_disabled {
        own.push(Attribute::new("disabled", "", None, false));
        own.push(Attribute::new("aria-disabled", "true", None, false));
    }
    merge_attributes(vec![own, extra])
}

fn handle_tab_keydown(
    evt: &KeyboardEvent,
    mut ctx: TabsContext,
    idx: usize,
    value: &str,
    is_disabled: bool,
) {
    if is_disabled {
        return;
    }
    let orientation = ctx.resolved_orientation();
    let should_loop = (ctx.roving_loop)();
    let activate_on_focus = (ctx.activate_on_focus)();
    let delta = match (orientation, evt.key()) {
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowRight))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowDown)) => Some(1isize),
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowLeft))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowUp)) => Some(-1isize),
        _ => None,
    };
    if let Some(step) = delta {
        evt.prevent_default();
        ctx.roving.focus_move(idx, step, should_loop);
        if activate_on_focus {
            let next_val = {
                let tabs = ctx.tabs.read();
                let pos = tabs.iter().position(|t| t.value == value).unwrap_or(idx);
                resolve_adjacent_enabled_index(&tabs, pos, step, should_loop)
                    .and_then(|i| tabs.get(i).map(|t| t.value.clone()))
            };
            if let Some(v) = next_val {
                ctx.select_tab(v, TabsChangeReason::KeyboardNavigation);
            }
        }
        return;
    }
    match evt.key() {
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            ctx.roving.focus_first();
            if activate_on_focus {
                let first = {
                    let tabs = ctx.tabs.read();
                    resolve_edge_enabled_index(&tabs, false)
                        .and_then(|i| tabs.get(i).map(|t| t.value.clone()))
                };
                if let Some(v) = first {
                    ctx.select_tab(v, TabsChangeReason::KeyboardNavigation);
                }
            }
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            ctx.roving.focus_last();
            if activate_on_focus {
                let last = {
                    let tabs = ctx.tabs.read();
                    resolve_edge_enabled_index(&tabs, true)
                        .and_then(|i| tabs.get(i).map(|t| t.value.clone()))
                };
                if let Some(v) = last {
                    ctx.select_tab(v, TabsChangeReason::KeyboardNavigation);
                }
            }
        }
        Key::Named(NamedKey::Enter) => {
            evt.prevent_default();
            ctx.select_tab(value.to_owned(), TabsChangeReason::KeyboardNavigation);
        }
        Key::Character(ref ch) if ch == " " => {
            evt.prevent_default();
            ctx.select_tab(value.to_owned(), TabsChangeReason::KeyboardNavigation);
        }
        _ => {}
    }
}

/// Interactive `role="tab"` button participating in roving keyboard navigation.
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_context::<TabsContext>();
    let value = props.value.clone();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let idx = props.index.unwrap_or_else(|| {
        let tabs = ctx.tabs.read();
        tabs.iter().find(|t| t.value == value).map_or(tabs.len(), |t| t.index)
    });

    let tab_id = ctx.tab_id(&value);
    let panel_id = ctx.panel_id(&value);
    ctx.roving.register(idx, tab_id.clone(), is_disabled);

    let reg_value = value.clone();
    use_effect(move || {
        ctx.register_tab(reg_value.clone(), idx, is_disabled);
    });

    let mut drop_tabs = ctx.tabs;
    let drop_value = value.clone();
    use_drop(move || {
        if let Ok(mut list) = drop_tabs.try_write() {
            list.retain(|entry| entry.value != drop_value);
        }
    });

    let is_selected = (ctx.value)() == value;
    let is_tab_stop = is_selected || ctx.roving.is_tab_stop(idx);
    let tab_index = if is_disabled || !is_tab_stop { "-1" } else { "0" };
    let merged = build_tab_attrs(
        tab_id,
        panel_id,
        is_selected,
        is_disabled,
        tab_index,
        ctx.resolved_orientation(),
        props.attributes,
    );

    let click_val = value.clone();
    let key_val = value;
    rsx! {
        button {
            r#type: "button",
            onmounted: move |evt| ctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(idx),
            onclick: move |_| {
                if !is_disabled {
                    ctx.roving.set_focused(idx);
                    ctx.select_tab(click_val.clone(), TabsChangeReason::TabPress);
                }
            },
            onkeydown: move |evt| handle_tab_keydown(&evt, ctx, idx, &key_val, is_disabled),
            ..merged,
            {props.children}
        }
    }
}
