//! Accessible accordion primitives with single/multiple open modes and arrow navigation.

use std::collections::HashSet;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{
    Orientation, RovingState, aria_bool, data_flag, use_roving_state, use_unique_id,
};

#[derive(Clone, Copy)]
struct AccordionCtx {
    open_items: Signal<HashSet<usize>>,
    allow_multiple: ReadSignal<bool>,
    collapsible: ReadSignal<bool>,
    horizontal: ReadSignal<bool>,
    roving_loop: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
}

#[derive(Clone, Copy)]
struct AccordionItemCtx {
    index: usize,
    disabled: ReadSignal<bool>,
    on_trigger_click: Callback<()>,
    trigger_id: Signal<String>,
    content_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Allows multiple items to remain expanded at once.
    #[props(default)]
    pub allow_multiple_open: ReadSignal<bool>,
    /// Allows collapsing the last open item.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub collapsible: ReadSignal<bool>,
    /// Horizontal navigation orientation when `true`, vertical when `false`.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    /// Disables all accordion items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Item`] sections.
    pub children: Element,
}

/// Top-level accordion container coordinating expanded items and keyboard navigation.
#[component]
pub fn Root(props: RootProps) -> Element {
    let open_items = use_signal(HashSet::<usize>::new);
    let roving = use_roving_state(0);

    use_context_provider(|| AccordionCtx {
        open_items,
        allow_multiple: props.allow_multiple_open,
        collapsible: props.collapsible,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        roving,
    });

    let orientation =
        if (props.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            "data-slot": "accordion",
            "data-orientation": orientation.as_str(),
            "data-disabled": aria_bool((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Item`].
#[derive(Props, Clone, PartialEq)]
pub struct ItemProps {
    /// Zero-based position inside [`Root`].
    pub index: usize,
    /// Opens this item initially when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Disables this item.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback invoked when this item's open state changes.
    #[props(default)]
    pub on_change: Callback<bool>,
    /// Callback invoked when this item's trigger is clicked.
    #[props(default)]
    pub on_trigger_click: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Header`]/[`Trigger`] and [`Content`] elements.
    pub children: Element,
}

/// Single collapsible accordion section.
#[component]
pub fn Item(props: ItemProps) -> Element {
    let mut ctx = use_context::<AccordionCtx>();
    let trigger_id = use_unique_id();
    let content_id = use_unique_id();

    use_hook(move || {
        if props.default_open {
            ctx.open_items.write().insert(props.index);
        }
    });

    let is_open = ctx.open_items.read().contains(&props.index);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let mut prev_open = use_hook(|| CopyValue::new(is_open));
    let on_change = props.on_change;
    use_effect(use_reactive!(|(is_open,)| {
        if *prev_open.peek() != is_open {
            prev_open.set(is_open);
            on_change.call(is_open);
        }
    }));
    use_context_provider(|| AccordionItemCtx {
        index: props.index,
        disabled: props.disabled,
        on_trigger_click: props.on_trigger_click,
        trigger_id,
        content_id,
    });

    rsx! {
        div {
            "data-slot": "accordion-item",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`].
    pub children: Element,
}

/// Semantic heading wrapper (`<h3>`) for an accordion [`Trigger`].
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! {
        h3 {
            "data-slot": "accordion-header",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label content.
    pub children: Element,
}

/// Button expanding or collapsing the parent [`Item`].
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let mut root = use_context::<AccordionCtx>();
    let item = use_context::<AccordionItemCtx>();
    let is_open = root.open_items.read().contains(&item.index);
    let is_disabled = (root.disabled)() || (item.disabled)();
    let tid = item.trigger_id.read().clone();
    let cid = item.content_id.read().clone();
    root.roving.register(item.index, tid.clone(), is_disabled);

    rsx! {
        button {
            id: "{tid}",
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls: "{cid}",
            "data-slot": "accordion-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| root.roving.register_mounted(item.index, evt.data()),
            onfocus: move |_| root.roving.set_focused(item.index),
            onclick: move |_| {
                if (root.disabled)() || (item.disabled)() {
                    return;
                }
                item.on_trigger_click.call(());
                let mut open = root.open_items.write();
                if open.contains(&item.index) {
                    if (root.collapsible)() || open.len() > 1 {
                        open.remove(&item.index);
                    }
                } else {
                    if !(root.allow_multiple)() {
                        open.clear();
                    }
                    open.insert(item.index);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let delta = match ((root.horizontal)(), evt.key()) {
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
    /// Expanded panel content.
    pub children: Element,
}

/// Region (`role="region"`) controlled by the parent item's [`Trigger`].
#[component]
pub fn Content(props: ContentProps) -> Element {
    let root = use_context::<AccordionCtx>();
    let item = use_context::<AccordionItemCtx>();
    if !root.open_items.read().contains(&item.index) {
        return rsx! {};
    }
    let tid = item.trigger_id.read().clone();
    let cid = item.content_id.read().clone();

    rsx! {
        div {
            id: "{cid}",
            role: "region",
            aria_labelledby: "{tid}",
            "data-slot": "accordion-content",
            "data-state": "open",
            "data-open": "true",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching `dioxus-ui` naming (`Accordion::Panel`).
pub use Content as Panel;
/// Alias matching `dioxus-ui` naming (`Accordion::PanelProps`).
pub use ContentProps as PanelProps;
