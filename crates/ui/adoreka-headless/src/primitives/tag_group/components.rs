//! Compound RSX components for `tag_group` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::context::{TagGroupCtx, TagSelectionCtx};
use crate::core::{aria_bool, use_roving_state, use_unique_id};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static = String> {
    /// Initial selected tag value.
    #[props(default)]
    pub default_value: Option<T>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Callback fired when a tag is removed.
    #[props(default)]
    pub on_remove: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`] and [`List`] elements.
    pub children: Element,
}

/// Single-select tag group container.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let label_id = use_unique_id();
    let roving = use_roving_state(0);
    let focused_index = roving.focused_index;
    let item_count = use_signal(|| 0usize);
    let selected = use_signal(|| props.default_value.into_iter().collect::<Vec<T>>());

    use_context_provider(|| TagGroupCtx {
        label_id,
        multiple: false,
        roving,
        focused_index,
        item_count,
    });
    use_context_provider(|| TagSelectionCtx {
        selected,
        multiple: false,
        on_change: props.on_value_change,
        on_remove: props.on_remove,
    });

    rsx! { div { "data-slot": "tag-group", ..props.attributes, {props.children} } }
}

/// Props for [`Multi`].
#[derive(Props, Clone, PartialEq)]
pub struct MultiProps<T: Clone + PartialEq + 'static = String> {
    /// Initial selected tag values.
    #[props(default)]
    pub default_value: Vec<T>,
    /// Callback fired when selection changes.
    #[props(default)]
    pub on_value_change: Callback<Vec<T>>,
    /// Callback fired when a tag is removed.
    #[props(default)]
    pub on_remove: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Label`] and [`List`] elements.
    pub children: Element,
}

/// Multi-select tag group container.
#[component]
pub fn Multi<T: Clone + PartialEq + 'static>(props: MultiProps<T>) -> Element {
    let label_id = use_unique_id();
    let roving = use_roving_state(0);
    let focused_index = roving.focused_index;
    let item_count = use_signal(|| 0usize);
    let selected = use_signal(|| props.default_value);

    use_context_provider(|| TagGroupCtx {
        label_id,
        multiple: true,
        roving,
        focused_index,
        item_count,
    });
    use_context_provider(|| TagSelectionCtx {
        selected,
        multiple: true,
        on_change: props.on_value_change,
        on_remove: props.on_remove,
    });

    rsx! { div { "data-slot": "tag-group", "data-multiple": "", ..props.attributes, {props.children} } }
}

/// Props for [`Label`].
#[derive(Props, Clone, PartialEq)]
pub struct LabelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Group label text.
    pub children: Element,
}

/// Accessible label linked to the sibling [`List`] via `aria-labelledby`.
#[component]
pub fn Label(props: LabelProps) -> Element {
    let ctx = use_context::<TagGroupCtx>();
    let lid = ctx.label_id.read().clone();
    rsx! { span { id: "{lid}", "data-slot": "tag-group-label", ..props.attributes, {props.children} } }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] and [`Empty`] elements.
    pub children: Element,
}

/// Tag list container exposing `role="grid"` so items may safely host remove buttons.
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<TagGroupCtx>();
    let lid = ctx.label_id.read().clone();
    rsx! {
        div {
            role: "grid",
            aria_labelledby: "{lid}",
            aria_multiselectable: aria_bool(ctx.multiple),
            "data-slot": "tag-group-list",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps<T: Clone + PartialEq + 'static = String> {
    /// Zero-based position inside [`List`].
    pub index: usize,
    /// Tag value.
    pub value: T,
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

/// Selectable, keyboard-removable tag item (`role="option"`, `aria-selected`).
#[component]
pub fn Item<T: Clone + PartialEq + 'static>(props: ItemProps<T>) -> Element {
    let mut gctx = use_context::<TagGroupCtx>();
    let sctx = use_context::<TagSelectionCtx<T>>();
    use_hook(move || {
        let next = (*gctx.item_count.peek()).max(props.index + 1);
        gctx.item_count.set(next);
    });

    let is_selected = sctx.selected.read().contains(&props.value);
    let item_id = gctx.roving.item_id(props.index);
    gctx.roving.register(props.index, item_id.clone(), false);
    let tab_index = if gctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let val_click = props.value.clone();
    let val_key = props.value.clone();
    let mut sctx_click = sctx.clone();
    let mut sctx_key = sctx;

    rsx! {
        div {
            role: "row",
            aria_selected: aria_bool(is_selected),
            "data-slot": "tag-group-row",
            div {
                id: "{item_id}",
                role: "gridcell",
                tabindex: "{tab_index}",
                "data-slot": "tag-group-item",
                "data-state": if is_selected { "selected" } else { "unselected" },
                onfocus: move |_| gctx.roving.set_focused(props.index),
                onclick: move |_| toggle_tag_selection(&mut sctx_click, val_click.clone()),
                onkeydown: move |evt: KeyboardEvent| match evt.key() {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        gctx.roving.focus_move(props.index, 1, true);
                    }
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        gctx.roving.focus_move(props.index, -1, true);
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
                        toggle_tag_selection(&mut sctx_key, val_key.clone());
                    }
                    Key::Character(ch) if ch == " " => {
                        evt.prevent_default();
                        toggle_tag_selection(&mut sctx_key, val_key.clone());
                    }
                    Key::Named(NamedKey::Backspace | NamedKey::Delete) => {
                        evt.prevent_default();
                        sctx_key.on_remove.call(val_key.clone());
                    }
                    _ => {}
                },
                ..props.attributes,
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
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "tag-group-remove",
            onclick: move |evt| {
                evt.stop_propagation();
                props.on_remove.call(());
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

/// Placeholder rendered when a tag group contains zero items.
#[component]
pub fn Empty(props: EmptyProps) -> Element {
    rsx! { div { "data-slot": "tag-group-empty", ..props.attributes, {props.children} } }
}
