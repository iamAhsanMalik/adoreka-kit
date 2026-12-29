//! Headless secondary studio navigation header (`[Back]` + `[Studio Switcher Menu]`).

use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use super::studio_menu::{StudioCloseCtx, StudioOption, render_studio_option};
use crate::core::attributes::use_sync_explicit_id;
use crate::core::{
    RovingState, aria_bool, data_flag, merge_attributes, use_escape_layer,
    use_outside_dismiss_when, use_roving_state, use_unique_id,
};

/// Props for [`StudioContextHeader`].
#[derive(Props, Clone, PartialEq)]
pub struct StudioContextHeaderProps {
    /// Active studio title.
    pub title: String,
    /// Identifier of the currently active studio option.
    #[props(default)]
    pub active_id: String,
    /// Optional secondary subtitle displayed beneath the title.
    #[props(default)]
    pub subtitle: Option<String>,
    /// Optional decorative icon representing the active studio.
    #[props(default)]
    pub icon: Option<Element>,
    /// Available studio options for the switcher menu.
    #[props(default)]
    pub studios: Vec<StudioOption>,
    /// Collapses the header into a compact rail presentation via `data-collapsed`.
    #[props(default = false)]
    pub collapsed: bool,
    /// Locks back navigation and studio switching (Dedicated Workspace Mode).
    #[props(default = false)]
    pub locked: bool,
    /// Visible label on the back button when expanded.
    #[props(default = "Esc".to_owned())]
    pub esc_label: String,
    /// Accessible name for the back button.
    #[props(default = "Back to workspace overview".to_owned())]
    pub back_aria_label: String,
    /// Accessible name for the studio switcher menu popup.
    #[props(default = "Switch studio".to_owned())]
    pub menu_aria_label: String,
    /// Optional decorative icon rendered inside the back button.
    #[props(default)]
    pub back_icon: Option<Element>,
    /// Optional decorative chevron/lock indicator rendered on the trigger button.
    #[props(default)]
    pub indicator_icon: Option<Element>,
    /// Invoked when the back button is activated while unlocked.
    #[props(default)]
    pub on_back: Option<EventHandler<()>>,
    /// Invoked with the chosen studio identifier while unlocked.
    #[props(default)]
    pub on_select_studio: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the outer header container.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Secondary studio navigation header with optional back action and switch-studio menu.
#[component]
pub fn StudioContextHeader(props: StudioContextHeaderProps) -> Element {
    let mut open = use_signal(|| false);
    let pending_focus = use_signal(|| None::<bool>);
    let root_id = use_unique_id();
    let trigger_id = use_unique_id();
    let menu_id = use_unique_id()();
    let trigger_mounted = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    use_sync_explicit_id(root_id, &props.attributes);
    let roving = use_roving_state(0);
    let close = StudioCloseCtx { open, trigger_mounted, trigger_id };

    let has_menu = !props.locked && !props.studios.is_empty() && props.on_select_studio.is_some();
    let collapsed = props.collapsed;
    let is_open = open() && has_menu && !collapsed;

    use_effect(use_reactive!(|(has_menu, collapsed)| {
        if (!has_menu || collapsed) && *open.peek() {
            open.set(false);
        }
    }));
    use_menu_focus_effect(open, pending_focus, roving);
    use_outside_dismiss_when(root_id, open, move || open.set(false));
    use_escape_layer(open, move || close.close_and_restore());
    roving.sync_items(
        props.studios.iter().enumerate().map(|(idx, _)| (roving.item_id(idx), false)).collect(),
    );

    let rid = root_id.read().clone();
    let merged = merge_attributes(vec![
        vec![Attribute::new("id", rid, None, false)],
        props.attributes.clone(),
    ]);
    let controls_id = is_open.then_some(menu_id.clone());

    rsx! {
        div {
            "data-slot": "studio-context-header",
            "data-collapsed": data_flag(props.collapsed),
            "data-locked": data_flag(props.locked),
            "data-open": data_flag(is_open),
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
            {render_back_button(&props, open)}
            if props.collapsed {
                if let Some(ic) = props.icon {
                    span { "data-slot": "studio-context-icon", title: props.title, {ic} }
                } else {
                    {
                        let initial = props
                            .title
                            .trim()
                            .chars()
                            .next()
                            .map_or_else(|| "·".to_owned(), |c| c.to_uppercase().collect());
                        rsx! {
                            span { "data-slot": "studio-context-icon", title: props.title, "{initial}" }
                        }
                    }
                }
            } else {
                {
                    render_trigger_button(
                        &props,
                        TriggerState {
                            trigger_id,
                            trigger_mounted,
                            open,
                            pending_focus,
                            roving,
                            has_menu,
                            is_open,
                            controls_id,
                        },
                    )
                }
            }
            if is_open {
                div {
                    id: menu_id,
                    role: "menu",
                    "aria-label": props.menu_aria_label,
                    "data-slot": "studio-context-menu",
                    for (idx, opt) in props.studios.into_iter().enumerate() {
                        {render_studio_option(idx, opt, &props.active_id, close, roving, props.on_select_studio)}
                    }
                }
            }
        }
    }
}

fn use_menu_focus_effect(
    open: Signal<bool>,
    mut pending_focus: Signal<Option<bool>>,
    roving: RovingState,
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

fn render_back_button(props: &StudioContextHeaderProps, mut open: Signal<bool>) -> Element {
    let locked = props.locked;
    let on_back = props.on_back;
    let is_disabled = locked || on_back.is_none();
    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            "aria-label": props.back_aria_label.clone(),
            "data-slot": "studio-context-back",
            "data-locked": data_flag(locked),
            onclick: move |_| {
                if !is_disabled {
                    open.set(false);
                    if let Some(handler) = on_back {
                        handler.call(());
                    }
                }
            },
            if let Some(ic) = props.back_icon.clone() {
                span { "data-slot": "studio-context-back-icon", aria_hidden: "true", {ic} }
            } else if props.collapsed {
                span { "data-slot": "studio-context-back-icon", aria_hidden: "true", "←" }
            }
            if !props.collapsed {
                span { "data-slot": "studio-context-back-label", {props.esc_label.clone()} }
            }
        }
    }
}

struct TriggerState {
    trigger_id: Signal<String>,
    trigger_mounted: CopyValue<Option<Rc<MountedData>>>,
    open: Signal<bool>,
    pending_focus: Signal<Option<bool>>,
    roving: RovingState,
    has_menu: bool,
    is_open: bool,
    controls_id: Option<String>,
}

fn render_trigger_button(props: &StudioContextHeaderProps, state: TriggerState) -> Element {
    let locked = props.locked;
    let mut open = state.open;
    let mut pending_focus = state.pending_focus;
    let mut trigger_mounted = state.trigger_mounted;
    let roving = state.roving;
    let has_menu = state.has_menu;
    rsx! {
        button {
            id: state.trigger_id.read().clone(),
            r#type: "button",
            disabled: locked || !has_menu,
            "data-slot": "studio-context-trigger",
            aria_haspopup: has_menu.then_some("menu"),
            aria_expanded: has_menu.then_some(aria_bool(state.is_open)),
            aria_controls: state.controls_id,
            onmounted: move |evt| trigger_mounted.set(Some(evt.data())),
            onclick: move |_| {
                if has_menu {
                    let next = !*open.peek();
                    open.set(next);
                }
            },
            onkeydown: move |evt| {
                if !has_menu {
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
            if let Some(ic) = props.icon.clone() {
                span { "data-slot": "studio-context-icon", aria_hidden: "true", {ic} }
            }
            span { "data-slot": "studio-context-meta",
                span { "data-slot": "studio-context-title", {props.title.clone()} }
                if let Some(sub) = props.subtitle.clone() {
                    span { "data-slot": "studio-context-subtitle", {sub} }
                }
            }
            if let Some(ind) = props.indicator_icon.clone() {
                span { "data-slot": "studio-context-indicator", aria_hidden: "true", {ind} }
            }
        }
    }
}
