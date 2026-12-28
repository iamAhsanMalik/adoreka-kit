//! Accessible collapsible disclosure primitives (`aria-expanded`, `aria-controls`).

use dioxus::prelude::*;

use crate::core::{
    aria_bool, data_flag, merge_attributes, use_controlled, use_id_or, use_unique_id,
};

#[derive(Clone, Copy)]
struct CollapsibleCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    keep_mounted: ReadSignal<bool>,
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
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Callback fired when expanded state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Optional custom element renderer receiving merged attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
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
    let is_disabled = (props.disabled)();
    if let Some(render) = props.r#as {
        let mut base = vec![
            Attribute::new("data-slot", "collapsible", None, false),
            Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
            Attribute::new("data-open", aria_bool(is_open), None, false),
            Attribute::new("data-disabled", aria_bool(is_disabled), None, false),
        ];
        if !is_open {
            base.push(Attribute::new("data-closed", "", None, false));
        }
        let merged = merge_attributes(vec![base, props.attributes]);
        return render.call(merged);
    }
    rsx! {
        div {
            "data-slot": "collapsible",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Optional custom element renderer receiving merged attributes.
    #[props(default)]
    pub r#as: Option<Callback<Vec<Attribute>, Element>>,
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
    let aria_controls = is_open.then_some(cid);

    if let Some(render) = props.r#as {
        let mut base = vec![
            Attribute::new("type", "button", None, false),
            Attribute::new("aria-expanded", aria_bool(is_open), None, false),
            Attribute::new("data-slot", "collapsible-trigger", None, false),
            Attribute::new("data-state", if is_open { "open" } else { "closed" }, None, false),
            Attribute::new("data-open", aria_bool(is_open), None, false),
            Attribute::new("data-disabled", aria_bool(is_disabled), None, false),
        ];
        if let Some(ref ctrl) = aria_controls {
            base.push(Attribute::new("aria-controls", ctrl.clone(), None, false));
        }
        if is_disabled {
            base.push(Attribute::new("disabled", "", None, false));
        }
        if !is_open {
            base.push(Attribute::new("data-closed", "", None, false));
        }
        let merged = merge_attributes(vec![base, props.attributes]);
        return render.call(merged);
    }

    rsx! {
        button {
            r#type: "button",
            aria_expanded: if is_open { "true" } else { "false" },
            aria_controls,
            disabled: is_disabled,
            "data-slot": "collapsible-trigger",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            onclick: move |_| ctx.set_open.call(!(ctx.open)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Content`].
#[derive(Props, Clone, PartialEq)]
pub struct ContentProps {
    /// Optional custom DOM ID overriding the generated content ID.
    #[props(default)]
    pub id: ReadSignal<Option<String>>,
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
    let cid = use_id_or(ctx.content_id, props.id);
    let is_open = (ctx.open)();
    if !is_open && !(ctx.keep_mounted)() {
        return rsx! {};
    }
    let is_disabled = (ctx.disabled)();

    rsx! {
        div {
            id: "{cid}",
            hidden: !is_open,
            "data-slot": "collapsible-content",
            "data-state": if is_open { "open" } else { "closed" },
            "data-open": aria_bool(is_open),
            "data-closed": data_flag(!is_open),
            "data-disabled": aria_bool(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching `dioxus-ui` naming (`Collapsible::Panel`).
pub use Content as Panel;
/// Alias matching `dioxus-ui` naming (`Collapsible::PanelProps`).
pub use ContentProps as PanelProps;
