//! Item, `RemoveButton`, and Empty components for `tag_group` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::context::{TagGroupCtx, TagItemCtx, TagSelectionCtx};
use crate::core::{aria_bool, data_flag};

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static = String> {
    /// Zero-based position inside [`super::List`].
    pub index: usize,
    /// Tag value.
    pub value: T,
    /// Disables this tag item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tag label and optional [`RemoveButton`].
    pub children: Element,
}

fn toggle_tag_selection<T: Clone + PartialEq + 'static>(sctx: &mut TagSelectionCtx<T>, val: T) {
    let mut next = sctx.selected.read().clone();
    if sctx.multiple {
        if let Some(pos) = next.iter().position(|v| v == &val) {
            next.remove(pos);
        } else {
            next.push(val);
        }
    } else {
        next = vec![val];
    }
    sctx.selected.set(next.clone());
    sctx.on_change.call(next);
}

fn handle_tag_keydown<T: Clone + PartialEq + 'static>(
    gctx: &TagGroupCtx,
    mut sctx: TagSelectionCtx<T>,
    idx: usize,
    val: &T,
    remove_item: Callback<()>,
    evt: &KeyboardEvent,
) {
    match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
            evt.prevent_default();
            gctx.roving.focus_move(idx, 1, true);
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
            evt.prevent_default();
            gctx.roving.focus_move(idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            gctx.roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            gctx.roving.focus_last();
        }
        Key::Named(NamedKey::Enter) => {
            evt.prevent_default();
            toggle_tag_selection(&mut sctx, val.clone());
        }
        Key::Character(ch) if ch == " " => {
            evt.prevent_default();
            toggle_tag_selection(&mut sctx, val.clone());
        }
        Key::Named(NamedKey::Escape) if !sctx.selected.peek().is_empty() => {
            evt.prevent_default();
            sctx.selected.set(Vec::new());
            sctx.on_change.call(Vec::new());
        }
        Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
            evt.prevent_default();
            remove_item.call(());
        }
        _ => {}
    }
}

/// Selectable, keyboard-removable tag item (`role="row"` + inner `role="gridcell"`).
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut gctx = use_context::<TagGroupCtx>();
    let sctx = use_context::<TagSelectionCtx<T>>();
    let mut registered = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if !registered.peek().eq(&true) {
            registered.set(true);
            if let Ok(mut count) = gctx.item_count.try_write() {
                *count = count.saturating_add(1);
            }
        }
    });
    use_drop(move || {
        let was_reg = registered.try_write().is_ok_and(|mut r| std::mem::replace(&mut *r, false));
        if was_reg && let Ok(mut count) = gctx.item_count.try_write() {
            *count = count.saturating_sub(1);
        }
    });

    let item_disabled = use_memo(move || (gctx.disabled)() || (props.disabled)());
    let idx = props.index;
    let val_remove = props.value.clone();
    let remove_item = use_callback(move |()| {
        if item_disabled() {
            return;
        }
        let next = gctx.roving.focus_move(idx, 1, false);
        if next == idx {
            gctx.roving.focus_move(idx, -1, false);
        }
        sctx.on_remove.call(val_remove.clone());
    });
    use_context_provider(|| TagItemCtx { disabled: item_disabled, remove: remove_item });

    let is_selected = sctx.selected.read().contains(&props.value);
    let is_disabled = item_disabled();
    let item_id = gctx.roving.item_id(idx);
    gctx.roving.register(idx, item_id.clone(), is_disabled);
    let tab_index = if gctx.roving.is_tab_stop(idx) { 0 } else { -1 };
    let val_click = props.value.clone();
    let val_key = props.value;
    let mut sctx_click = sctx;

    rsx! {
        div {
            id: "{item_id}",
            role: "row",
            tabindex: "{tab_index}",
            aria_rowindex: "{idx + 1}",
            aria_selected: aria_bool(is_selected),
            aria_disabled: is_disabled.then_some("true"),
            "data-slot": "tag-group-row",
            "data-state": if is_selected { "selected" } else { "unselected" },
            "data-selected": aria_bool(is_selected),
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| gctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| gctx.roving.set_focused(idx),
            onclick: move |_| {
                if !item_disabled() {
                    toggle_tag_selection(&mut sctx_click, val_click.clone());
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                if !item_disabled() {
                    handle_tag_keydown(&gctx, sctx, idx, &val_key, remove_item, &evt);
                }
            },
            ..props.attributes,
            div {
                role: "gridcell",
                aria_colindex: "1",
                "data-slot": "tag-group-item",
                {props.children}
            }
        }
    }
}

/// Props for [`RemoveButton`].
#[derive(Props, Clone, PartialEq)]
pub struct RemoveButtonProps {
    /// Screen-reader label for removing the tag.
    #[props(default = "Remove".to_string())]
    pub aria_label: String,
    /// Callback fired when clicked.
    #[props(default)]
    pub on_remove: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button icon or label.
    #[props(default)]
    pub children: Element,
}

/// Native remove button placed inside a tag [`Item`].
#[component]
pub fn RemoveButton(props: RemoveButtonProps) -> Element {
    let item_ctx = try_use_context::<TagItemCtx>();
    let item_disabled = item_ctx.is_some_and(|c| (c.disabled)());
    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            disabled: item_disabled,
            aria_disabled: item_disabled.then_some("true"),
            aria_label: "{props.aria_label}",
            "data-slot": "tag-group-remove",
            "data-disabled": data_flag(item_disabled),
            onclick: move |evt| {
                evt.stop_propagation();
                if !item_disabled {
                    props.on_remove.call(());
                    if let Some(ctx) = item_ctx {
                        ctx.remove.call(());
                    }
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Empty`].
#[derive(Props, Clone, PartialEq)]
pub struct EmptyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Empty-state message.
    pub children: Element,
}

/// Placeholder rendered only when a tag group contains zero items.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    let ctx = use_context::<TagGroupCtx>();
    if *ctx.item_count.read() > 0 {
        return rsx! {};
    }
    rsx! { div { "data-slot": "tag-group-empty", ..props.attributes, {props.children} } }
}
