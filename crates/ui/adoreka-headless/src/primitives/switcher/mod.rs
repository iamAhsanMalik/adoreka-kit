//! Headless searchable workspace/scope switcher listbox primitive.

mod options;

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    aria_bool, data_flag, dom, merge_attributes, use_escape_layer, use_outside_dismiss_when,
    use_roving_state, use_unique_id,
};

pub use options::{ScopeOption, filter_scopes};
use options::{render_scope_actions, render_scope_option};

/// Props for [`ScopeSwitcher`].
#[derive(Props, Clone, PartialEq)]
pub struct ScopeSwitcherProps {
    /// Available scopes to choose from.
    pub options: Vec<ScopeOption>,
    /// Currently active scope identifier.
    pub active_id: String,
    /// Heading label for the listbox group.
    #[props(default = "Workspaces".to_owned())]
    pub group_label: String,
    /// Placeholder text inside the search input.
    #[props(default = "Filter workspaces...".to_owned())]
    pub search_placeholder: String,
    /// Optional primary footer action label (for example `"New workspace"`).
    #[props(default)]
    pub create_label: Option<String>,
    /// Optional secondary footer action label.
    #[props(default)]
    pub secondary_label: Option<String>,
    /// Optional management footer action label.
    #[props(default)]
    pub manage_label: Option<String>,
    /// Starts with the popup expanded when `true` (ignored while `locked` is `true`).
    #[props(default = false)]
    pub default_open: bool,
    /// Locks switching to the active scope, disabling the trigger and suppressing the popover.
    #[props(default = false)]
    pub locked: bool,
    /// Invoked with the selected scope id.
    #[props(default)]
    pub on_select: Option<EventHandler<String>>,
    /// Invoked when the create footer action is clicked.
    #[props(default)]
    pub on_create: Option<EventHandler<()>>,
    /// Invoked when the secondary footer action is clicked.
    #[props(default)]
    pub on_secondary: Option<EventHandler<()>>,
    /// Invoked when the manage footer action is clicked.
    #[props(default)]
    pub on_manage: Option<EventHandler<()>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

#[derive(Clone, Copy)]
pub(super) struct ScopeCloseCtx {
    open: Signal<bool>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    trigger_id: Signal<String>,
}

impl ScopeCloseCtx {
    pub(super) fn close_and_restore(mut self) {
        self.open.set(false);
        let mounted = self.trigger_mounted.try_peek().ok().and_then(|g| g.clone());
        let tid = self.trigger_id.try_peek().ok().map(|s| s.clone()).unwrap_or_default();
        dom::focus_mounted(mounted, &tid);
    }
}

/// Searchable scope/workspace selector with `listbox` popup semantics.
#[component]
pub fn ScopeSwitcher(props: ScopeSwitcherProps) -> Element {
    let mut open = use_signal(|| props.default_open && !props.locked);
    let mut query = use_signal(String::new);
    let pending_focus = use_signal(|| None::<bool>);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    use_sync_explicit_id(root_id, &props.attributes);
    let listbox_id = use_unique_id()();
    let roving = use_roving_state(0);
    let close = ScopeCloseCtx { open, trigger_mounted, trigger_id };
    let locked = props.locked;
    let is_open = !locked && open();

    use_effect(use_reactive!(|(locked,)| {
        if locked && *open.peek() {
            open.set(false);
        }
    }));
    use_scope_focus_effect(open, pending_focus, roving);
    use_outside_dismiss_when(root_id, open, move || open.set(false));
    use_escape_layer(open, move || close.close_and_restore());

    let active_label = props
        .options
        .iter()
        .find(|opt| opt.id == props.active_id)
        .map_or_else(|| props.active_id.clone(), |opt| opt.label.clone());
    let filtered = filter_scopes(&props.options, &query());
    roving
        .sync_items(filtered.iter().enumerate().map(|(i, _)| (roving.item_id(i), false)).collect());
    let rid = root_id.read().clone();
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", rid, None, false)], props.attributes]);
    let controls_id = is_open.then_some(listbox_id.clone());

    rsx! {
        div {
            "data-slot": "scope-switcher",
            "data-open": data_flag(is_open),
            "data-locked": data_flag(props.locked),
            onkeydown: move |evt| {
                #[cfg(not(target_arch = "wasm32"))]
                if evt.key() == Key::Named(NamedKey::Escape) && is_open {
                    evt.prevent_default();
                    close.close_and_restore();
                }
                #[cfg(target_arch = "wasm32")]
                let _ = evt;
            },
            ..merged,
            {render_scope_trigger(TriggerCfg { trigger_id, trigger_mounted, locked: props.locked, is_open, controls_id, open, pending_focus, roving, active_label })}
            if is_open {
                div {
                    "data-slot": "scope-switcher-popover",
                    input {
                        r#type: "search",
                        value: query(),
                        placeholder: props.search_placeholder,
                        "aria-label": props.group_label.clone(),
                        "data-slot": "scope-switcher-search",
                        oninput: move |evt| query.set(evt.value()),
                        onkeydown: move |evt| match evt.key() {
                            Key::Named(NamedKey::ArrowDown) => { evt.prevent_default(); roving.focus_first(); }
                            Key::Named(NamedKey::ArrowUp) => { evt.prevent_default(); roving.focus_last(); }
                            #[cfg(not(target_arch = "wasm32"))]
                            Key::Named(NamedKey::Escape) => { evt.prevent_default(); close.close_and_restore(); }
                            _ => {}
                        },
                    }
                    div {
                        id: listbox_id.clone(),
                        role: "listbox",
                        "aria-label": props.group_label,
                        "data-slot": "scope-switcher-list",
                        for (idx, opt) in filtered.into_iter().enumerate() {
                            {render_scope_option(idx, opt, &props.active_id, close, query, roving, props.on_select)}
                        }
                    }
                    {render_scope_actions(close, props.create_label, props.on_create, props.secondary_label, props.on_secondary, props.manage_label, props.on_manage)}
                }
            }
        }
    }
}

fn use_scope_focus_effect(
    open: Signal<bool>,
    mut pending_focus: Signal<Option<bool>>,
    roving: crate::core::RovingState,
) {
    use_effect(move || {
        let pending = *pending_focus.read();
        if !open() {
            if pending.is_some() {
                pending_focus.set(None);
            }
        } else if let Some(first) = pending
            && roving.has_enabled_item()
        {
            pending_focus.set(None);
            if first {
                roving.focus_first();
            } else {
                roving.focus_last();
            }
        }
    });
}

struct TriggerCfg {
    trigger_id: Signal<String>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    locked: bool,
    is_open: bool,
    controls_id: Option<String>,
    open: Signal<bool>,
    pending_focus: Signal<Option<bool>>,
    roving: crate::core::RovingState,
    active_label: String,
}

fn render_scope_trigger(cfg: TriggerCfg) -> Element {
    let mut open = cfg.open;
    let mut pending_focus = cfg.pending_focus;
    let mut trigger_mounted = cfg.trigger_mounted;
    let locked = cfg.locked;
    let roving = cfg.roving;
    rsx! {
        button {
            id: cfg.trigger_id.read().clone(),
            r#type: "button",
            disabled: locked,
            "data-slot": "scope-switcher-trigger",
            aria_haspopup: (!locked).then_some("listbox"),
            aria_expanded: (!locked).then_some(aria_bool(cfg.is_open)),
            aria_controls: cfg.controls_id,
            onmounted: move |evt| trigger_mounted.set(Some(evt.data())),
            onclick: move |_| {
                if !locked {
                    let next = !*open.peek();
                    open.set(next);
                }
            },
            onkeydown: move |evt| {
                if locked {
                    return;
                }
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        if *open.peek() { roving.focus_first(); } else { pending_focus.set(Some(true)); open.set(true); }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        if *open.peek() { roving.focus_last(); } else { pending_focus.set(Some(false)); open.set(true); }
                    }
                    _ => {}
                }
            },
            {cfg.active_label}
        }
    }
}
