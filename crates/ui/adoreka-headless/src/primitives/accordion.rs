//! Accessible accordion primitives with single/multiple open modes and arrow navigation.

use std::collections::HashSet;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    Orientation, RovingState, aria_bool, data_flag, merge_attributes, use_animated_open,
    use_roving_state, use_unique_id,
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
    index: Signal<usize>,
    disabled: ReadSignal<bool>,
    on_trigger_click: Signal<Callback<()>>,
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
    let (index_prop, click_prop, change_prop) =
        (props.index, props.on_trigger_click, props.on_change);
    let mut index_sig = use_signal(|| index_prop);
    let mut on_trigger_click = use_signal(|| click_prop);
    let mut on_change = use_signal(|| change_prop);
    use_effect(use_reactive!(|(index_prop, click_prop, change_prop)| {
        if *index_sig.peek() != index_prop {
            index_sig.set(index_prop);
        }
        if *on_trigger_click.peek() != click_prop {
            on_trigger_click.set(click_prop);
        }
        if *on_change.peek() != change_prop {
            on_change.set(change_prop);
        }
    }));

    use_hook(move || {
        if props.default_open {
            let allow_multi = *ctx.allow_multiple.peek();
            let mut open = ctx.open_items.write();
            if allow_multi || open.is_empty() {
                open.insert(props.index);
            }
        }
    });

    use_drop(move || {
        if let Ok(idx) = index_sig.try_peek().map(|g| *g)
            && let Ok(mut open) = ctx.open_items.try_write()
        {
            open.remove(&idx);
        }
    });

    let cur_index = *index_sig.read();
    let is_open = ctx.open_items.read().contains(&cur_index);
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let mut prev_open = use_hook(|| CopyValue::new(is_open));
    use_effect(use_reactive!(|(is_open,)| {
        if *prev_open.peek() != is_open {
            prev_open.set(is_open);
            on_change.peek().call(is_open);
        }
    }));
    use_context_provider(|| AccordionItemCtx {
        index: index_sig,
        disabled: props.disabled,
        on_trigger_click,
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
    use_sync_explicit_id(item.trigger_id, &props.attributes);
    let idx = *item.index.read();
    let is_open = root.open_items.read().contains(&idx);
    let is_disabled = (root.disabled)() || (item.disabled)();
    let tid = item.trigger_id.read().clone();
    let cid = item.content_id.read().clone();
    root.roving.register(idx, tid.clone(), is_disabled);
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tid, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls: "{cid}",
            "data-slot": "accordion-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| root.roving.register_mounted(*item.index.peek(), evt.data()),
            onfocus: move |_| root.roving.set_focused(*item.index.peek()),
            onclick: move |_| {
                if (root.disabled)() || (item.disabled)() {
                    return;
                }
                let cur = *item.index.peek();
                item.on_trigger_click.peek().call(());
                let mut open = root.open_items.write();
                if open.contains(&cur) {
                    if (root.collapsible)() || open.len() > 1 {
                        open.remove(&cur);
                    }
                } else {
                    if !(root.allow_multiple)() {
                        open.clear();
                    }
                    open.insert(cur);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let cur = *item.index.peek();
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
                root.roving.focus_move(cur, delta, (root.roving_loop)());
            },
            ..merged,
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
    use_sync_explicit_id(item.content_id, &props.attributes);
    let open_memo = use_memo(move || root.open_items.read().contains(&*item.index.read()));
    let anim = use_animated_open(open_memo);
    if !anim.render() {
        return rsx! {};
    }
    let is_open = open_memo();
    let tid = item.trigger_id.read().clone();
    let cid = item.content_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", cid, None, false)], props.attributes]);

    rsx! {
        div {
            role: "region",
            aria_labelledby: "{tid}",
            "data-slot": "accordion-content",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            onmounted: move |evt| anim.onmounted(evt.data()),
            ..merged,
            {props.children}
        }
    }
}

/// Alias matching `dioxus-ui` naming (`Accordion::Panel`).
pub use Content as Panel;
/// Alias matching `dioxus-ui` naming (`Accordion::PanelProps`).
pub use ContentProps as PanelProps;
