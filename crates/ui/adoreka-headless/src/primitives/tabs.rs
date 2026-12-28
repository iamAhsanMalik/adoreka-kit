//! Accessible tabs primitives (`tablist`, `tab`, `tabpanel`) with roving tabindex.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    Orientation, RovingState, aria_bool, data_flag, merge_attributes, use_controlled,
    use_roving_state,
};

#[derive(Clone, Copy)]
struct TabsCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    horizontal: ReadSignal<bool>,
    roving_loop: ReadSignal<bool>,
    disabled: ReadSignal<bool>,
    roving: RovingState,
    tab_ids: Signal<Vec<Option<String>>>,
    panel_ids: Signal<Vec<Option<String>>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled active tab value.
    pub value: ReadSignal<Option<String>>,
    /// Default active tab value when uncontrolled.
    #[props(default)]
    pub default_value: String,
    /// Horizontal tablist when `true`, vertical when `false`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub horizontal: ReadSignal<bool>,
    /// Wraps arrow-key focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    /// Disables all tabs inside this group.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when the active tab changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`List`] and [`Panel`] elements.
    pub children: Element,
}

/// Top-level tabs container managing selection state and orientation.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let roving = use_roving_state(0);
    let tab_ids = use_signal(Vec::new);
    let panel_ids = use_signal(Vec::new);

    use_context_provider(|| TabsCtx {
        value,
        set_value,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        disabled: props.disabled,
        roving,
        tab_ids,
        panel_ids,
    });

    let orientation =
        if (props.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            "data-slot": "tabs",
            "data-orientation": orientation.as_str(),
            "data-disabled": aria_bool((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`List`].
#[derive(Props, Clone, PartialEq)]
pub struct ListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Tab`] buttons.
    pub children: Element,
}

/// Tablist bar exposing `role="tablist"` and `aria-orientation`.
#[component]
pub fn List(props: ListProps) -> Element {
    let ctx = use_context::<TabsCtx>();
    let orientation =
        if (ctx.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "tablist",
            aria_orientation: orientation.as_str(),
            "data-slot": "tabs-list",
            "data-orientation": orientation.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Unique tab value matching its corresponding [`Panel`].
    pub value: String,
    /// Zero-based position inside [`List`].
    pub index: usize,
    /// Disables this tab.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab trigger label.
    pub children: Element,
}

fn set_slot(mut sig: Signal<Vec<Option<String>>>, idx: usize, val: Option<String>) {
    if sig.peek().get(idx).cloned().flatten() != val {
        let mut list = sig.write();
        if list.len() <= idx {
            list.resize(idx + 1, None);
        }
        if let Some(slot) = list.get_mut(idx) {
            *slot = val;
        }
    }
}

/// Selectable tab button (`role="tab"`, `aria-selected`, roving `tabindex`).
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_context::<TabsCtx>();
    let idx = props.index;
    let is_selected = ctx.value.read().as_str() == props.value;
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_id_sig = use_signal(|| ctx.roving.item_id(idx));
    use_sync_explicit_id(tab_id_sig, &props.attributes);
    let tab_id = tab_id_sig.read().clone();
    let controlled_panel = ctx.panel_ids.read().get(idx).cloned().flatten();
    ctx.roving.register(idx, tab_id.clone(), is_disabled);

    let mut last_idx = use_hook(|| CopyValue::new(idx));
    use_effect(use_reactive!(|(idx,)| {
        let cur_id = tab_id_sig.read().clone();
        let prev = *last_idx.peek();
        if prev != idx {
            set_slot(ctx.tab_ids, prev, None);
            last_idx.set(idx);
        }
        set_slot(ctx.tab_ids, idx, Some(cur_id));
    }));
    use_drop(move || {
        if let Ok(prev) = last_idx.try_peek().map(|g| *g)
            && let Ok(mut list) = ctx.tab_ids.try_write()
            && let Some(slot) = list.get_mut(prev)
        {
            *slot = None;
        }
    });
    use_effect(use_reactive!(|(is_selected, idx)| {
        if is_selected {
            ctx.roving.set_focused(idx);
        }
    }));

    let tab_index = if ctx.roving.is_tab_stop(idx) { 0 } else { -1 };
    let val_click = props.value.clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", tab_id, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            role: "tab",
            disabled: is_disabled,
            aria_selected: if is_selected { "true" } else { "false" },
            aria_controls: controlled_panel,
            tabindex: "{tab_index}",
            "data-slot": "tabs-tab",
            "data-state": if is_selected { "active" } else { "inactive" },
            "data-selected": data_flag(is_selected),
            "data-disabled": aria_bool(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(idx, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(idx),
            onclick: move |_| {
                if (ctx.disabled)() || (props.disabled)() {
                    return;
                }
                ctx.roving.set_focused(idx);
                if ctx.value.peek().as_str() != val_click {
                    ctx.set_value.call(val_click.clone());
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let delta = match ((ctx.horizontal)(), evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => 1,
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => -1,
                    (_, Key::Named(NamedKey::Home)) => {
                        evt.prevent_default();
                        ctx.roving.focus_first();
                        return;
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        evt.prevent_default();
                        ctx.roving.focus_last();
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                ctx.roving.focus_move(idx, delta, (ctx.roving_loop)());
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Tab value associated with this panel.
    pub value: String,
    /// Zero-based panel index.
    pub index: usize,
    /// Keeps the panel mounted with `hidden` when inactive.
    #[props(default = false)]
    pub keep_mounted: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Panel contents.
    pub children: Element,
}

/// Content region (`role="tabpanel"`) shown when its matching [`Tab`] is active.
#[component]
pub fn Panel(props: PanelProps) -> Element {
    let mut ctx = use_context::<TabsCtx>();
    let idx = props.index;
    let is_selected = ctx.value.read().as_str() == props.value;
    let should_render = is_selected || props.keep_mounted;
    let fallback_tab_id = ctx.roving.item_id(idx);
    let panel_id_sig = use_signal(|| format!("{fallback_tab_id}-panel"));
    use_sync_explicit_id(panel_id_sig, &props.attributes);
    let panel_id = panel_id_sig.read().clone();
    let tab_id = ctx.tab_ids.read().get(idx).and_then(Clone::clone).unwrap_or(fallback_tab_id);
    let mut last_idx = use_hook(|| CopyValue::new(idx));
    use_effect(use_reactive!(|(idx, should_render)| {
        let cur_pid = panel_id_sig.read().clone();
        let prev = *last_idx.peek();
        if prev != idx {
            set_slot(ctx.panel_ids, prev, None);
            last_idx.set(idx);
        }
        set_slot(ctx.panel_ids, idx, should_render.then_some(cur_pid));
    }));
    use_drop(move || {
        if let Ok(prev) = last_idx.try_peek().map(|g| *g)
            && let Ok(mut list) = ctx.panel_ids.try_write()
            && let Some(slot) = list.get_mut(prev)
        {
            *slot = None;
        }
    });
    if !should_render {
        return rsx! {};
    }
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", panel_id, None, false)], props.attributes]);

    rsx! {
        div {
            role: "tabpanel",
            aria_labelledby: "{tab_id}",
            hidden: !is_selected,
            tabindex: "0",
            "data-slot": "tabs-panel",
            "data-state": if is_selected { "active" } else { "inactive" },
            ..merged,
            {props.children}
        }
    }
}

/// Alias matching Base UI naming (`Tabs::Content`).
pub use Panel as Content;
/// Alias matching Base UI naming (`Tabs::Trigger`).
pub use Tab as Trigger;
