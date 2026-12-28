//! Compound [`SidebarProvider`], [`SidebarTrigger`], and [`use_sidebar`] primitives.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag, use_controlled, use_global_shortcut};

/// Reactive context exposed by [`SidebarProvider`] and consumed via [`use_sidebar`].
#[derive(Clone, Copy)]
pub struct SidebarContext {
    open: Memo<bool>,
    collapsed: Memo<bool>,
    set_open: Callback<bool>,
    set_collapsed: Callback<bool>,
}

impl SidebarContext {
    /// Returns `true` when the sidebar drawer/panel is open.
    #[must_use]
    pub fn open(&self) -> bool {
        (self.open)()
    }

    /// Returns `true` when the sidebar is collapsed into compact mode.
    #[must_use]
    pub fn collapsed(&self) -> bool {
        (self.collapsed)()
    }

    /// Sets the sidebar open state.
    pub fn set_open(&self, open: bool) {
        self.set_open.call(open);
    }

    /// Sets the sidebar collapsed state.
    pub fn set_collapsed(&self, collapsed: bool) {
        self.set_collapsed.call(collapsed);
    }

    /// Toggles the sidebar open state.
    pub fn toggle_open(&self) {
        self.set_open.call(!(self.open)());
    }

    /// Toggles the sidebar collapsed state.
    pub fn toggle_collapsed(&self) {
        self.set_collapsed.call(!(self.collapsed)());
    }
}

/// Returns the nearest ancestor [`SidebarContext`].
pub fn use_sidebar() -> SidebarContext {
    use_context::<SidebarContext>()
}

/// Props for [`SidebarProvider`].
#[derive(Props, Clone, PartialEq)]
pub struct SidebarProviderProps {
    /// Controlled open state (for mobile drawers or toggleable panels).
    #[props(default)]
    pub open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default = true)]
    pub default_open: bool,
    /// Controlled collapsed state.
    #[props(default)]
    pub collapsed: ReadSignal<Option<bool>>,
    /// Initial collapsed state when uncontrolled.
    #[props(default = false)]
    pub default_collapsed: bool,
    /// Callback invoked when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback invoked when collapsed state changes.
    #[props(default)]
    pub on_collapsed_change: Callback<bool>,
    /// Registers the global `Ctrl+B` / `Cmd+B` toggle shortcut when `true`.
    #[props(default = true)]
    pub enable_shortcut: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Descendant sidebar and layout content.
    pub children: Element,
}

/// Context provider coordinating sidebar open/collapsed state and `Ctrl+B` / `Cmd+B` toggle.
#[component]
pub fn SidebarProvider(props: SidebarProviderProps) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let (collapsed, set_collapsed) =
        use_controlled(props.collapsed, props.default_collapsed, props.on_collapsed_change);

    let enable_shortcut = props.enable_shortcut;
    let mut enable_shortcut_sig = use_signal(|| enable_shortcut);
    use_effect(use_reactive!(|(enable_shortcut,)| {
        if *enable_shortcut_sig.peek() != enable_shortcut {
            enable_shortcut_sig.set(enable_shortcut);
        }
    }));

    use_global_shortcut("b", true, move || {
        if *enable_shortcut_sig.peek() {
            set_collapsed.call(!collapsed());
        }
    });

    let ctx = SidebarContext { open, collapsed, set_open, set_collapsed };
    use_context_provider(|| ctx);

    let is_open = open();
    let is_collapsed = collapsed();
    rsx! {
        div {
            "data-slot": "sidebar-provider",
            "data-open": data_flag(is_open),
            "data-collapsed": data_flag(is_collapsed),
            "data-state": if is_collapsed { "collapsed" } else { "expanded" },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`SidebarTrigger`].
#[derive(Props, Clone, PartialEq)]
pub struct SidebarTriggerProps {
    /// Accessible button label.
    #[props(default = "Toggle sidebar".to_owned())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional button icon or text.
    #[props(default)]
    pub children: Element,
}

/// Button toggling the ancestor [`SidebarProvider`] collapsed state.
#[component]
pub fn SidebarTrigger(props: SidebarTriggerProps) -> Element {
    let ctx = use_sidebar();
    let is_collapsed = ctx.collapsed();
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            aria_expanded: aria_bool(!is_collapsed),
            "data-slot": "sidebar-trigger",
            "data-collapsed": data_flag(is_collapsed),
            "data-state": if is_collapsed { "collapsed" } else { "expanded" },
            onclick: move |_| ctx.toggle_collapsed(),
            ..props.attributes,
            {props.children}
        }
    }
}
