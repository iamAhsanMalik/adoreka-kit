//! `Accordion::Trigger` button toggling the parent [`super::Item`] with roving focus.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{AccordionChangeReason, AccordionContext, AccordionItemContext};
use super::data_attrs;
use crate::core::attributes::use_sync_explicit_id;
use crate::core::events::push_flag_attr;
use crate::core::{Orientation, aria_bool, data_flag, merge_attributes};

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes merged onto the `<button>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label content.
    pub children: Element,
}

/// Native `<button type="button">` controlling the associated [`super::Panel`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut root = use_context::<AccordionContext>();
    let item = use_context::<AccordionItemContext>();
    use_sync_explicit_id(item.trigger_id, &props.attributes);

    let is_open = item.is_open(&root);
    let is_disabled = item.is_disabled(&root);
    let tid = item.trigger_id.read().clone();
    let cid = item.panel_id.read().clone();
    root.roving.register(item.index, tid.clone(), is_disabled);

    let mut base = vec![
        Attribute::new("id", tid, None, false),
        Attribute::new("data-slot", "accordion-trigger", None, false),
        Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
        Attribute::new(data_attrs::OPEN, aria_bool(is_open), None, false),
        Attribute::new(data_attrs::INDEX, item.index.to_string(), None, false),
    ];
    if let Some(closed) = data_flag(!is_open) {
        base.push(Attribute::new("data-closed", closed, None, false));
    }
    push_flag_attr(&mut base, data_attrs::PANEL_OPEN, is_open);
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: aria_bool(is_open),
            aria_controls: "{cid}",
            onmounted: move |evt| root.roving.register_mounted(item.index, evt.data()),
            onfocus: move |_| root.roving.set_focused(item.index),
            onclick: move |_| {
                if item.is_disabled(&root) {
                    return;
                }
                item.on_trigger_click.call(());
                let val = item.value.peek().clone();
                root.toggle_item(
                    &val,
                    (item.disabled)(),
                    AccordionChangeReason::TriggerPress,
                    item.on_open_change,
                );
            },
            onkeydown: move |evt: KeyboardEvent| {
                let is_horiz = root.effective_orientation() == Orientation::Horizontal;
                let delta = match (is_horiz, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => 1,
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => -1,
                    (_, Key::Named(NamedKey::Home)) => {
                        evt.prevent_default();
                        root.roving.focus_first();
                        return;
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        evt.prevent_default();
                        root.roving.focus_last();
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                root.roving.focus_move(item.index, delta, (root.roving_loop)());
            },
            ..merged,
            {props.children}
        }
    }
}
