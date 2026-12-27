//! Accessible slide-over drawer primitives (`role="dialog"`, focus trap, Escape dismiss).

use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{
    aria_bool, use_controlled, use_escape_layer, use_focus_trap, use_outside_scroll_lock,
    use_unique_id,
};

/// Edge from which the drawer panel slides in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerSide {
    /// Slide in from the left edge.
    Left,
    /// Slide in from the right edge.
    #[default]
    Right,
    /// Slide in from the top edge.
    Top,
    /// Slide in from the bottom edge.
    Bottom,
}

impl DrawerSide {
    /// Returns the `data-side` attribute token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

#[derive(Clone, Copy)]
struct DrawerCtx {
    open: Memo<bool>,
    set_open: Callback<bool>,
    side: DrawerSide,
    popup_id: Signal<String>,
    title_id: Signal<String>,
    desc_id: Signal<String>,
    has_title: Signal<bool>,
    has_desc: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Edge from which the drawer slides in.
    #[props(default)]
    pub side: DrawerSide,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Child [`Trigger`], [`Backdrop`], and [`Popup`] elements.
    pub children: Element,
}

/// Top-level drawer state coordinator.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let popup_id = use_unique_id();
    let title_id = use_unique_id();
    let desc_id = use_unique_id();
    let has_title = use_signal(|| false);
    let has_desc = use_signal(|| false);
    use_context_provider(|| DrawerCtx {
        open,
        set_open,
        side: props.side,
        popup_id,
        title_id,
        desc_id,
        has_title,
        has_desc,
    });
    rsx! { {props.children} }
}

/// Props for [`Trigger`].
#[derive(Props, Clone, PartialEq)]
pub struct TriggerProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Trigger label.
    pub children: Element,
}

/// Button opening the drawer.
#[component]
pub fn Trigger(props: TriggerProps) -> Element {
    let ctx = use_context::<DrawerCtx>();
    let is_open = (ctx.open)();
    let pid = ctx.popup_id.read().clone();
    rsx! {
        button {
            r#type: "button",
            aria_haspopup: "dialog",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            "data-slot": "drawer-trigger",
            onclick: move |_| ctx.set_open.call(true),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Backdrop`].
#[derive(Props, Clone, PartialEq)]
pub struct BackdropProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative backdrop overlay clicking which closes the drawer.
#[component]
pub fn Backdrop(props: BackdropProps) -> Element {
    let ctx = use_context::<DrawerCtx>();
    if !(ctx.open)() {
        return rsx! {};
    }
    rsx! {
        div {
            role: "presentation",
            aria_hidden: "true",
            "data-slot": "drawer-backdrop",
            "data-state": "open",
            "data-side": ctx.side.as_str(),
            onclick: move |_| ctx.set_open.call(false),
            onkeydown: move |evt: KeyboardEvent| {
                if matches!(evt.key(), dioxus::prelude::keyboard_types::Key::Named(dioxus::prelude::keyboard_types::NamedKey::Escape)) {
                    ctx.set_open.call(false);
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Drawer content.
    pub children: Element,
}

/// Modal drawer dialog surface trapping focus and listening for Escape.
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<DrawerCtx>();
    use_focus_trap(ctx.popup_id, ctx.open);
    use_outside_scroll_lock(ctx.popup_id, ctx.open);
    use_escape_layer(ctx.open, move || {
        if (ctx.open)() {
            ctx.set_open.call(false);
        }
    });

    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let tid = ctx.title_id.read().clone();
    let did = ctx.desc_id.read().clone();
    let labelledby = (*ctx.has_title.read()).then_some(tid);
    let describedby = (*ctx.has_desc.read()).then_some(did);
    rsx! {
        div {
            id: "{pid}",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            tabindex: "-1",
            "data-slot": "drawer-popup",
            "data-state": "open",
            "data-side": ctx.side.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Handle`].
#[derive(Props, Clone, PartialEq)]
pub struct HandleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative drag-handle bar rendered inside bottom/top drawers.
#[component]
pub fn Handle(props: HandleProps) -> Element {
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "drawer-handle",
            ..props.attributes,
        }
    }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Heading text.
    pub children: Element,
}

/// Accessible drawer title wired to `aria-labelledby`.
#[component]
pub fn Title(props: TitleProps) -> Element {
    let mut ctx = use_context::<DrawerCtx>();
    use_effect(move || {
        if !*ctx.has_title.peek() {
            ctx.has_title.set(true);
        }
    });
    use_drop(move || {
        if *ctx.has_title.peek() {
            ctx.has_title.set(false);
        }
    });
    let tid = ctx.title_id.read().clone();
    rsx! { h2 { id: "{tid}", "data-slot": "drawer-title", ..props.attributes, {props.children} } }
}

/// Props for [`Description`].
#[derive(Props, Clone, PartialEq)]
pub struct DescriptionProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Supporting description text.
    pub children: Element,
}

/// Accessible drawer description wired to `aria-describedby`.
#[component]
pub fn Description(props: DescriptionProps) -> Element {
    let mut ctx = use_context::<DrawerCtx>();
    use_effect(move || {
        if !*ctx.has_desc.peek() {
            ctx.has_desc.set(true);
        }
    });
    use_drop(move || {
        if *ctx.has_desc.peek() {
            ctx.has_desc.set(false);
        }
    });
    let did = ctx.desc_id.read().clone();
    rsx! { p { id: "{did}", "data-slot": "drawer-description", ..props.attributes, {props.children} } }
}

/// Props for [`Close`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Close button label.
    pub children: Element,
}

/// Button closing the parent drawer.
#[component]
pub fn Close(props: CloseProps) -> Element {
    let ctx = use_context::<DrawerCtx>();
    rsx! {
        button {
            r#type: "button",
            "data-slot": "drawer-close",
            onclick: move |_| ctx.set_open.call(false),
            ..props.attributes,
            {props.children}
        }
    }
}
