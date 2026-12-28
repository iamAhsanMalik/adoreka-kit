//! Dockable workspace pane primitives and layout serialization helpers.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state, use_unique_id};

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

/// Encodes [`DockLayoutState`] into a compact pipe-delimited string with `\` and `|` escaped.
pub fn encode_layout(state: &DockLayoutState) -> String {
    let zoom = escape_field(state.zoomed_pane.as_deref().unwrap_or(""));
    let tab = escape_field(state.active_tab.as_deref().unwrap_or(""));
    format!("v1|{}|{zoom}|{tab}", state.split_pct.clamp(10, 90))
}

/// Decodes a string emitted by [`encode_layout`], falling back to defaults on invalid input.
pub fn decode_layout(raw: &str) -> DockLayoutState {
    let parts = split_escaped(raw);
    if parts.first().map(String::as_str) != Some("v1") {
        return DockLayoutState { split_pct: 50, zoomed_pane: None, active_tab: None };
    }
    DockLayoutState {
        split_pct: parts.get(1).and_then(|s| s.parse::<u8>().ok()).unwrap_or(50).clamp(10, 90),
        zoomed_pane: parts.get(2).filter(|s| !s.is_empty()).cloned(),
        active_tab: parts.get(3).filter(|s| !s.is_empty()).cloned(),
    }
}

fn escape_field(raw: &str) -> String {
    raw.chars().fold(String::with_capacity(raw.len()), |mut out, ch| {
        if matches!(ch, '\\' | '|') {
            out.push('\\');
        }
        out.push(ch);
        out
    })
}

fn split_escaped(raw: &str) -> Vec<String> {
    let (mut parts, mut cur, mut esc) = (Vec::new(), String::new(), false);
    for ch in raw.chars() {
        match (esc, ch) {
            (true, c) => {
                cur.push(c);
                esc = false;
            }
            (false, '\\') => esc = true,
            (false, '|') => parts.push(std::mem::take(&mut cur)),
            (false, c) => cur.push(c),
        }
    }
    if esc {
        cur.push('\\');
    }
    parts.push(cur);
    parts
}

#[derive(Clone, Copy)]
struct DockPaneCtx {
    panel_id: Signal<String>,
    active_tab_id: Signal<Option<String>>,
}

#[derive(Clone, Copy)]
struct DockTabListCtx {
    roving: RovingState,
    next_index: CopyValue<usize>,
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
    rsx! { div { "data-slot": "dock-split", "data-orientation": props.orientation.as_str(), ..props.attributes, {props.children} } }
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
    let (panel_id, active_tab_id) = (use_unique_id(), use_signal(|| None::<String>));
    use_context_provider(|| DockPaneCtx { panel_id, active_tab_id });
    rsx! { section { id: (!props.id.is_empty()).then_some(props.id), "data-slot": "dock-pane", ..props.attributes, {props.children} } }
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

/// Tablist bar inside a pane header (`role="tablist"`) with horizontal roving tabindex.
#[component]
pub fn TabList(props: TabListProps) -> Element {
    let roving = use_roving_state(0).with_tabbable_when_empty(true);
    let next_index = use_hook(|| CopyValue::new(0usize));
    use_context_provider(|| DockTabListCtx { roving, next_index });
    rsx! { div { role: "tablist", aria_orientation: "horizontal", "data-slot": "dock-tablist", ..props.attributes, {props.children} } }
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

/// Dock pane tab button (`role="tab"`, `aria-selected`, roving `tabindex`).
#[component]
pub fn Tab(props: TabProps) -> Element {
    if try_use_context::<DockTabListCtx>().is_some() {
        return rsx! {
            RovingDockTab { active: props.active, on_select: props.on_select, attributes: props.attributes, {props.children} }
        };
    }
    rsx! {
        button { r#type: "button", role: "tab", aria_selected: aria_bool(props.active), "data-slot": "dock-tab", "data-active": data_flag(props.active), onclick: move |_| props.on_select.call(()), ..props.attributes, {props.children} }
    }
}

#[component]
fn RovingDockTab(
    active: bool,
    on_select: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let list_ctx = use_context::<DockTabListCtx>();
    let pane_ctx = try_use_context::<DockPaneCtx>();
    let index = use_hook(|| {
        let mut next = list_ctx.next_index;
        let idx = next.try_peek().ok().map_or(0, |g| *g);
        let _ = next.try_write().map(|mut g| *g = idx.saturating_add(1));
        idx
    });
    let tab_id = list_ctx.roving.item_id(index);
    list_ctx.roving.register(index, tab_id.clone(), false);
    let (reg_id, drop_id) = (tab_id.clone(), tab_id.clone());
    use_effect(use_reactive!(|(active,)| {
        if !active {
            return;
        }
        list_ctx.roving.set_focused(index);
        if let Some(mut pane) = pane_ctx
            && pane.active_tab_id.peek().as_deref() != Some(reg_id.as_str())
        {
            pane.active_tab_id.set(Some(reg_id.clone()));
        }
    }));
    use_drop(move || {
        let _ = pane_ctx.and_then(|mut pane| {
            let matches =
                pane.active_tab_id.try_peek().is_ok_and(|g| g.as_deref() == Some(drop_id.as_str()));
            if matches { pane.active_tab_id.try_write().ok().map(|mut g| *g = None) } else { None }
        });
    });
    let tab_index = if list_ctx.roving.is_tab_stop(index) { "0" } else { "-1" };
    let aria_controls = active.then(|| pane_ctx.map(|p| p.panel_id.read().clone())).flatten();
    rsx! {
        button {
            id: "{tab_id}", r#type: "button", role: "tab",
            aria_selected: aria_bool(active), aria_controls, tabindex: "{tab_index}",
            "data-slot": "dock-tab", "data-active": data_flag(active),
            onmounted: move |evt| list_ctx.roving.register_mounted(index, evt.data()),
            onfocus: move |_| list_ctx.roving.set_focused(index),
            onclick: move |_| { list_ctx.roving.set_focused(index); on_select.call(()); },
            onkeydown: move |evt: KeyboardEvent| handle_dock_tab_key(&evt, index, list_ctx.roving),
            ..attributes, {children}
        }
    }
}

fn handle_dock_tab_key(evt: &KeyboardEvent, index: usize, roving: RovingState) {
    let handled = match evt.key() {
        Key::Named(NamedKey::ArrowRight) => roving.focus_move(index, 1, true),
        Key::Named(NamedKey::ArrowLeft) => roving.focus_move(index, -1, true),
        Key::Named(NamedKey::Home) => roving.focus_first(),
        Key::Named(NamedKey::End) => roving.focus_last(),
        _ => return,
    };
    let _ = handled;
    evt.prevent_default();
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
    rsx! { button { r#type: "button", aria_label: "{props.aria_label}", "data-slot": "dock-close", onclick: move |_| props.on_click.call(()), ..props.attributes, {props.children} } }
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
    rsx! { button { r#type: "button", aria_label: if props.zoomed { "Restore pane" } else { "Maximize pane" }, aria_pressed: aria_bool(props.zoomed), "data-slot": "dock-zoom", onclick: move |_| props.on_click.call(()), ..props.attributes, {props.children} } }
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
    let pane_ctx = try_use_context::<DockPaneCtx>();
    let panel_id = pane_ctx.map(|p| p.panel_id.read().clone());
    let labelled_by = pane_ctx.and_then(|p| p.active_tab_id.read().clone());
    rsx! { div { id: panel_id, role: "tabpanel", aria_labelledby: labelled_by, "data-slot": "dock-panel", ..props.attributes, {props.children} } }
}
