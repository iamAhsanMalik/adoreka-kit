//! `Tabs::Tab` (`role="tab"`) button with roving keyboard focus and `use_drop` cleanup.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::{Orientation, aria_bool, merge_attributes};

use super::context::{
    ActiveTabMetrics, TabsChangeReason, TabsContext, resolve_edge_enabled_index,
    resolve_next_enabled_index,
};
use super::data_attrs;

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Unique value linking this tab to its [`super::Panel`].
    pub value: String,
    /// Disables activation and skips this tab during arrow navigation.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes merged onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab label content.
    pub children: Element,
}

fn handle_arrow_key(ctx: &mut TabsContext, current_value: &str, key: &Key) -> bool {
    let list = ctx.tabs.read().clone();
    let Some(cur_idx) = list.iter().position(|t| t.value == current_value) else {
        return false;
    };
    let loop_focus = (ctx.loop_focus)();
    let target = match ((ctx.orientation)(), key) {
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowRight))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowDown)) => {
            resolve_next_enabled_index(&list, cur_idx, true, loop_focus)
        }
        (Orientation::Horizontal, Key::Named(NamedKey::ArrowLeft))
        | (Orientation::Vertical, Key::Named(NamedKey::ArrowUp)) => {
            resolve_next_enabled_index(&list, cur_idx, false, loop_focus)
        }
        (_, Key::Named(NamedKey::Home)) => resolve_edge_enabled_index(&list, false),
        (_, Key::Named(NamedKey::End)) => resolve_edge_enabled_index(&list, true),
        _ => return false,
    };
    if let Some(idx) = target
        && let Some(entry) = list.get(idx)
    {
        if let (Ok(to), Ok(from)) = (isize::try_from(idx), isize::try_from(cur_idx)) {
            ctx.roving.focus_move(cur_idx, to.saturating_sub(from), loop_focus);
        }
        if (ctx.activate_on_focus)() {
            ctx.request_select(entry.value.clone(), TabsChangeReason::None);
        }
        return true;
    }
    false
}

/// Interactive `role="tab"` button.
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_context::<TabsContext>();
    let value = props.value.clone();
    let id_sig = use_signal(|| ctx.tab_id(&value));
    use_sync_explicit_id(id_sig, &props.attributes);

    let reg_val = value.clone();
    use_effect(move || {
        ctx.register_tab(reg_val.clone(), id_sig.read().clone(), (props.disabled)());
    });
    let drop_val = value.clone();
    use_drop(move || ctx.unregister_tab(&drop_val));

    let is_active = ctx.is_active(&value);
    let is_disabled = (props.disabled)();
    let tid = id_sig.read().clone();
    let pid = ctx.panel_id(&value);

    let mut base = vec![
        Attribute::new("id", tid, None, false),
        Attribute::new("data-slot", "tabs-tab", None, false),
        Attribute::new(data_attrs::ORIENTATION, (ctx.orientation)().as_str(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::ACTIVE, is_active);
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    let (click_val, key_val, mount_val) = (value.clone(), value.clone(), value);
    rsx! {
        button {
            r#type: "button",
            role: "tab",
            disabled: is_disabled,
            aria_selected: aria_bool(is_active),
            aria_controls: "{pid}",
            tabindex: if is_active { "0" } else { "-1" },
            onclick: move |_| {
                if !(props.disabled)() {
                    ctx.request_select(click_val.clone(), TabsChangeReason::None);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let key = evt.key();
                if matches!(key, Key::Named(NamedKey::Enter))
                    || matches!(&key, Key::Character(c) if c == " ")
                {
                    if !(props.disabled)() {
                        evt.prevent_default();
                        ctx.request_select(key_val.clone(), TabsChangeReason::None);
                    }
                    return;
                }
                if handle_arrow_key(&mut ctx, &key_val, &key) {
                    evt.prevent_default();
                }
            },
            onmounted: move |evt| {
                if !ctx.is_active(&mount_val) {
                    return;
                }
                let origin = ctx.list_origin;
                let mut metrics = ctx.active_tab_metrics;
                spawn(async move {
                    let Some((lx, ly, lw, lh)) = *origin.read() else { return };
                    if let Ok(r) = evt.data().get_client_rect().await {
                        metrics.set(Some(ActiveTabMetrics {
                            left: r.origin.x - lx,
                            right: (lx + lw) - (r.origin.x + r.size.width),
                            top: r.origin.y - ly,
                            bottom: (ly + lh) - (r.origin.y + r.size.height),
                            width: r.size.width,
                            height: r.size.height,
                        }));
                    }
                });
            },
            ..merged,
            {props.children}
        }
    }
}
