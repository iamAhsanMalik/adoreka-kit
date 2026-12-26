//! Accessible collapsible disclosure primitives (`aria-expanded`, `aria-controls`).

use dioxus::prelude::*;

use crate::core::{data_flag, use_controlled, use_unique_id};

#[derive(Clone, Copy)]
struct CollapsibleCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    keep_mounted: bool,
    content_id: Signal<String>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled expanded state.
    pub open: ReadSignal<Option<bool>>,
    /// Default expanded state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Disables toggling.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Keeps [`Content`] mounted with `hidden` when closed.
    #[props(default = false)]
    pub keep_mounted: bool,
    /// Callback fired when expanded state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Trigger`] and [`Content`] elements.
    pub children: Element,
}

/// Disclosure container managing open/closed state and ARIA wiring.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let content_id = use_unique_id();

    use_context_provider(|| CollapsibleCtx {
        open,
        set_open,
        disabled: props.disabled,
        keep_mounted: props.keep_mounted,
        content_id,
    });

    let is_open = open();
    rsx! {
        div {
            "data-slot": "collapsible",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": data_flag((props.disabled)()),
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

/// Button toggling the parent [`Root`] disclosure.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<CollapsibleCtx>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let cid = ctx.content_id.read().clone();

    rsx! {
        button {
            r#type: "button",
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls: "{cid}",
            disabled: is_disabled,
            "data-slot": "collapsible-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            onclick: move |_| ctx.set_open.call(!(ctx.open)()),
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
    /// Collapsible panel content.
    pub children: Element,
}

/// Region revealed or collapsed by [`Trigger`].
#[component]
pub fn Content(props: ContentProps) -> Element {
    let ctx = use_context::<CollapsibleCtx>();
    let is_open = (ctx.open)();
    if !is_open && !ctx.keep_mounted {
        return rsx! {};
    }
    let cid = ctx.content_id.read().clone();

    rsx! {
        div {
            id: "{cid}",
            hidden: !is_open,
            "data-slot": "collapsible-content",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": data_flag(is_open),
            "data-closed": data_flag(!is_open),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching `dioxus-ui` naming (`Collapsible::Panel`).
pub use Content as Panel;
/// Alias matching `dioxus-ui` naming (`Collapsible::PanelProps`).
pub use ContentProps as PanelProps;
