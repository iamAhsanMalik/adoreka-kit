//! Dockable workspace pane primitives and layout serialization helpers.

use dioxus::prelude::*;

use crate::core::{aria_bool, data_flag};

/// Split orientation for dock containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockOrientation {
    /// Horizontal pane split.
    #[default]
    Horizontal,
    /// Vertical pane split.
    Vertical,
}

impl DockOrientation {
    /// Returns the `data-orientation` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Serializable snapshot of active dock pane ratios and active tab.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DockLayoutState {
    /// Primary split ratio percentage (`10..=90`).
    pub split_pct: u8,
    /// Currently zoomed pane identifier, if any.
    pub zoomed_pane: Option<String>,
    /// Currently active tab identifier, if any.
    pub active_tab: Option<String>,
}

/// Encodes [`DockLayoutState`] into a compact pipe-delimited string.
pub fn encode_layout(state: &DockLayoutState) -> String {
    let zoom = state.zoomed_pane.as_deref().unwrap_or("");
    let tab = state.active_tab.as_deref().unwrap_or("");
    format!("v1|{}|{zoom}|{tab}", state.split_pct.clamp(10, 90))
}

/// Decodes a string emitted by [`encode_layout`], falling back to defaults on invalid input.
pub fn decode_layout(raw: &str) -> DockLayoutState {
    let mut parts = raw.split('|');
    if parts.next() != Some("v1") {
        return DockLayoutState { split_pct: 50, zoomed_pane: None, active_tab: None };
    }
    let split_pct = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(50).clamp(10, 90);
    let zoomed_pane = parts.next().filter(|s| !s.is_empty()).map(str::to_string);
    let active_tab = parts.next().filter(|s| !s.is_empty()).map(str::to_string);
    DockLayoutState { split_pct, zoomed_pane, active_tab }
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child splits and panes.
    pub children: Element,
}

/// Top-level dock workspace container.
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! { div { "data-slot": "dock", ..props.attributes, {props.children} } }
}

/// Props for [`Split`].
#[derive(Props, Clone, PartialEq)]
pub struct SplitProps {
    /// Split axis.
    #[props(default)]
    pub orientation: DockOrientation,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Pane`] elements.
    pub children: Element,
}

/// Split layout container.
#[component]
pub fn Split(props: SplitProps) -> Element {
    rsx! {
        div {
            "data-slot": "dock-split",
            "data-orientation": props.orientation.as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Pane`].
#[derive(Props, Clone, PartialEq)]
pub struct PaneProps {
    /// Unique pane identifier.
    #[props(default)]
    pub id: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Header`] and [`Panel`] elements.
    pub children: Element,
}

/// Individual dockable pane container.
#[component]
pub fn Pane(props: PaneProps) -> Element {
    rsx! {
        section {
            id: (!props.id.is_empty()).then_some(props.id),
            "data-slot": "dock-pane",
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
    /// Child [`TabList`] and pane action buttons.
    pub children: Element,
}

/// Pane header bar.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { div { "data-slot": "dock-header", ..props.attributes, {props.children} } }
}

/// Props for [`TabList`].
#[derive(Props, Clone, PartialEq)]
pub struct TabListProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Tab`] buttons.
    pub children: Element,
}

/// Tablist bar inside a pane header (`role="tablist"`).
#[component]
pub fn TabList(props: TabListProps) -> Element {
    rsx! { div { role: "tablist", "data-slot": "dock-tablist", ..props.attributes, {props.children} } }
}

/// Props for [`Tab`].
#[derive(Props, Clone, PartialEq)]
pub struct TabProps {
    /// Marks this tab active.
    #[props(default = false)]
    pub active: bool,
    /// Click callback.
    #[props(default)]
    pub on_select: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Tab title.
    pub children: Element,
}

/// Dock pane tab button (`role="tab"`, `aria-selected`).
#[component]
pub fn Tab(props: TabProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "tab",
            aria_selected: aria_bool(props.active),
            "data-slot": "dock-tab",
            "data-active": data_flag(props.active),
            onclick: move |_| props.on_select.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`CloseButton`].
#[derive(Props, Clone, PartialEq)]
pub struct CloseButtonProps {
    /// Accessible button label.
    #[props(default = "Close pane".to_string())]
    pub aria_label: String,
    /// Close callback.
    #[props(default)]
    pub on_click: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button closing a dock tab or pane.
#[component]
pub fn CloseButton(props: CloseButtonProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: "{props.aria_label}",
            "data-slot": "dock-close",
            onclick: move |_| props.on_click.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`ZoomButton`].
#[derive(Props, Clone, PartialEq)]
pub struct ZoomButtonProps {
    /// Marks the pane zoomed/maximized.
    #[props(default = false)]
    pub zoomed: bool,
    /// Toggle callback.
    #[props(default)]
    pub on_click: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Icon/label.
    #[props(default)]
    pub children: Element,
}

/// Button toggling maximized state for a dock pane.
#[component]
pub fn ZoomButton(props: ZoomButtonProps) -> Element {
    rsx! {
        button {
            r#type: "button",
            aria_label: if props.zoomed { "Restore pane" } else { "Maximize pane" },
            aria_pressed: aria_bool(props.zoomed),
            "data-slot": "dock-zoom",
            onclick: move |_| props.on_click.call(()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Panel`].
#[derive(Props, Clone, PartialEq)]
pub struct PanelProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Active tab body content.
    pub children: Element,
}

/// Dock pane body panel (`role="tabpanel"`).
#[component]
pub fn Panel(props: PanelProps) -> Element {
    rsx! { div { role: "tabpanel", "data-slot": "dock-panel", ..props.attributes, {props.children} } }
}
