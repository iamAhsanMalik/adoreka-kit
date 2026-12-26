//! Accessible tabs primitives (`tablist`, `tab`, `tabpanel`) with roving tabindex.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, roving_next_index, use_controlled, use_unique_id};

#[derive(Clone, Copy)]
struct TabsCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    horizontal: bool,
    roving_loop: bool,
    base_id: Signal<String>,
    tab_count: Signal<usize>,
    focused_index: Signal<usize>,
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
    #[props(default = true)]
    pub horizontal: bool,
    /// Wraps arrow-key focus at ends when `true`.
    #[props(default = true)]
    pub roving_loop: bool,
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
    let base_id = use_unique_id();
    let tab_count = use_signal(|| 0usize);
    let focused_index = use_signal(|| 0usize);

    use_context_provider(|| TabsCtx {
        value,
        set_value,
        horizontal: props.horizontal,
        roving_loop: props.roving_loop,
        base_id,
        tab_count,
        focused_index,
    });

    let orientation =
        if props.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            "data-slot": "tabs",
            "data-orientation": orientation.as_str(),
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
    let orientation = if ctx.horizontal { Orientation::Horizontal } else { Orientation::Vertical };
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

/// Selectable tab button (`role="tab"`, `aria-selected`, roving `tabindex`).
#[component]
pub fn Tab(props: TabProps) -> Element {
    let mut ctx = use_context::<TabsCtx>();
    use_hook(move || {
        let next_len = (*ctx.tab_count.peek()).max(props.index + 1);
        ctx.tab_count.set(next_len);
    });

    let is_selected = ctx.value.read().as_str() == props.value;
    let is_disabled = (props.disabled)();
    let tab_index = if is_selected || *ctx.focused_index.read() == props.index { 0 } else { -1 };
    let base = ctx.base_id.read().clone();
    let tab_id = format!("{base}-tab-{}", props.value);
    let panel_id = format!("{base}-panel-{}", props.value);
    let val_click = props.value.clone();

    rsx! {
        button {
            id: "{tab_id}",
            r#type: "button",
            role: "tab",
            disabled: is_disabled,
            aria_selected: if is_selected { "true" } else { "false" },
            aria_controls: "{panel_id}",
            tabindex: "{tab_index}",
            "data-slot": "tabs-tab",
            "data-state": if is_selected { "active" } else { "inactive" },
            "data-selected": data_flag(is_selected),
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |_| ctx.set_value.call(val_click.clone()),
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.tab_count.peek();
                let delta = match (ctx.horizontal, evt.key()) {
                    (true, Key::Named(NamedKey::ArrowRight))
                    | (false, Key::Named(NamedKey::ArrowDown)) => 1,
                    (true, Key::Named(NamedKey::ArrowLeft))
                    | (false, Key::Named(NamedKey::ArrowUp)) => -1,
                    (_, Key::Named(NamedKey::Home)) => {
                        evt.prevent_default();
                        ctx.focused_index.set(0);
                        return;
                    }
                    (_, Key::Named(NamedKey::End)) => {
                        evt.prevent_default();
                        ctx.focused_index.set(count.saturating_sub(1));
                        return;
                    }
                    _ => return,
                };
                evt.prevent_default();
                ctx.focused_index.set(roving_next_index(props.index, count, delta, ctx.roving_loop));
            },
            ..props.attributes,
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
    let ctx = use_context::<TabsCtx>();
    let is_selected = ctx.value.read().as_str() == props.value;
    if !is_selected && !props.keep_mounted {
        return rsx! {};
    }
    let base = ctx.base_id.read().clone();
    let tab_id = format!("{base}-tab-{}", props.value);
    let panel_id = format!("{base}-panel-{}", props.value);

    rsx! {
        div {
            id: "{panel_id}",
            role: "tabpanel",
            aria_labelledby: "{tab_id}",
            hidden: !is_selected,
            tabindex: "0",
            "data-slot": "tabs-panel",
            "data-state": if is_selected { "active" } else { "inactive" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching Base UI naming (`Tabs::Content`).
pub use Panel as Content;
/// Alias matching Base UI naming (`Tabs::Trigger`).
pub use Tab as Trigger;
