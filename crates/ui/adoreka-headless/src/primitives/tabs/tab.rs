//! `Tabs::Tab` (`role="tab"`) button with roving keyboard navigation and `use_drop` cleanup.

use dioxus::prelude::*;
use keyboard_types::NamedKey;

use super::context::{
    ActiveTabMetrics, TabsChangeReason, TabsContext, resolve_edge_enabled_index,
    resolve_next_enabled_index, use_tabs_context,
};
use super::data_attrs;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::roving::Orientation;
use crate::core::{aria_bool, merge_attributes};

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Unique value linking this tab to its [`super::Panel`].
    pub value: String,
    /// Disables user activation and skips this tab during arrow-key roving focus.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional global attributes merged onto the tab button.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab label content.
    pub children: Element,
}

/// Computes the next target tab index for keyboard navigation keys.
fn handle_navigation_key(ctx: &mut TabsContext, current_value: &str, key: &Key) -> bool {
    let orientation = (ctx.orientation)();
    let loop_focus = (ctx.loop_focus)();
    let list = ctx.tabs.read().clone();
    let Some(current_idx) = list.iter().position(|t| t.value == current_value) else {
        return false;
    };

    let target_idx = match (orientation, key) {
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowRight))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowDown)) => {
            resolve_next_enabled_index(&list, current_idx, true, loop_focus)
        }
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowLeft))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowUp)) => {
            resolve_next_enabled_index(&list, current_idx, false, loop_focus)
        }
        (_, Key::Named(NamedKey::Home)) => resolve_edge_enabled_index(&list, false),
        (_, Key::Named(NamedKey::End)) => resolve_edge_enabled_index(&list, true),
        _ => return false,
    };

    if let Some(idx) = target_idx
        && let Some(target) = list.get(idx)
    {
        ctx.roving.focus_index(idx);
        if (ctx.activate_on_focus)() {
            ctx.request_select(target.value.clone(), TabsChangeReason::None);
        }
        return true;
    }
    false
}

/// Renders an accessible `role="tab"` button.
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_tabs_context();
    let value = props.value.clone();
    let tab_id_sig = use_signal(|| ctx.tab_id(&value));
    use_sync_explicit_id(tab_id_sig, &props.attributes);
    let resolved_id = tab_id_sig();

    let is_disabled = (props.disabled)();
    let is_active = ctx.is_active(&value);
    let panel_id = ctx.panel_id(&value);
    let orientation_attr = (ctx.orientation)().as_str();
    let direction_attr = ctx.activation_direction.read().as_str();

    {
        let reg_value = value.clone();
        let reg_id = resolved_id.clone();
        let mut reg_ctx = ctx;
        use_effect(move || {
            reg_ctx.register_tab(reg_value.clone(), reg_id.clone(), (props.disabled)());
        });
    }

    {
        let drop_value = value.clone();
        let mut drop_ctx = ctx;
        use_drop(move || {
            drop_ctx.unregister_tab(&drop_value);
        });
    }

    let tabindex = if is_active { "0" } else { "-1" };
    let mut attrs = vec![
        Attribute::new("id", resolved_id, None, false),
        Attribute::new("type", "button", None, false),
        Attribute::new("role", "tab", None, false),
        Attribute::new("aria-selected", aria_bool(is_active), None, false),
        Attribute::new("aria-controls", panel_id, None, false),
        Attribute::new("tabindex", tabindex, None, false),
        Attribute::new(data_attrs::ORIENTATION, orientation_attr, None, false),
        Attribute::new(data_attrs::ACTIVATION_DIRECTION, direction_attr, None, false),
    ];
    push_flag_attr(&mut attrs, data_attrs::ACTIVE, is_active);
    push_flag_attr(&mut attrs, data_attrs::DISABLED, is_disabled);
    if is_disabled {
        attrs.push(Attribute::new("aria-disabled", "true", None, false));
    }

    let merged = merge_attributes(vec![attrs, props.attributes]);
    let click_value = value.clone();
    let key_value = value.clone();
    let mount_value = value;

    rsx! {
        button {
            ..merged,
            onclick: move |_| {
                if !(props.disabled)() {
                    ctx.request_select(click_value.clone(), TabsChangeReason::None);
                }
            },
            onkeydown: move |event: KeyboardEvent| {
                let key = event.key();
                let is_activate = matches!(key, Key::Named(NamedKey::Enter))
                    || matches!(&key, Key::Character(c) if c == " ");
                if is_activate {
                    if !(props.disabled)() {
                        event.prevent_default();
                        ctx.request_select(key_value.clone(), TabsChangeReason::None);
                    }
                    return;
                }
                if handle_navigation_key(&mut ctx, &key_value, &key) {
                    event.prevent_default();
                }
            },
            onmounted: move |event: MountedEvent| {
                if !ctx.is_active(&mount_value) {
                    return;
                }
                let list_origin = ctx.list_origin;
                let mut metrics_sig = ctx.active_tab_metrics;
                spawn(async move {
                    let Some((lx, ly, lw, lh)) = *list_origin.read() else {
                        return;
                    };
                    if let Ok(rect) = event.data().get_client_rect().await {
                        metrics_sig.set(Some(ActiveTabMetrics {
                            left: rect.origin.x - lx,
                            right: (lx + lw) - (rect.origin.x + rect.size.width),
                            top: rect.origin.y - ly,
                            bottom: (ly + lh) - (rect.origin.y + rect.size.height),
                            width: rect.size.width,
                            height: rect.size.height,
                        }));
                    }
                });
            },
            {props.children}
        }
    }
}
