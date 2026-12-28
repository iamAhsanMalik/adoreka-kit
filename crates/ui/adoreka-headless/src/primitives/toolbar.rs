//! Accessible toolbar primitive with roving-tabindex keyboard navigation (`role="toolbar"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::attributes::use_sync_explicit_id;
use crate::core::{Orientation, RovingState, data_flag, merge_attributes, use_roving_state};

#[derive(Clone, Copy)]
struct ToolbarCtx {
    disabled: ReadSignal<bool>,
    horizontal: Signal<bool>,
    roving_loop: ReadSignal<bool>,
    roving: RovingState,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Disables all controls inside the toolbar.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Horizontal navigation when `true`, vertical when `false`.
    #[props(default)]
    pub horizontal: Option<ReadSignal<bool>>,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    /// Accessible label for the toolbar container.
    #[props(default)]
    pub aria_label: Option<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Button`] and [`Separator`] elements.
    pub children: Element,
}

/// Grouping container exposing `role="toolbar"` and `aria-orientation`.
#[component]
pub fn Root(props: RootProps) -> Element {
    let roving = use_roving_state(0);
    let is_horiz = props.horizontal.is_none_or(|h| h());
    let mut horizontal_sig = use_signal(|| is_horiz);
    use_effect(use_reactive!(|(is_horiz,)| {
        if *horizontal_sig.peek() != is_horiz {
            horizontal_sig.set(is_horiz);
        }
    }));
    use_context_provider(|| ToolbarCtx {
        disabled: props.disabled,
        horizontal: horizontal_sig,
        roving_loop: props.roving_loop,
        roving,
    });

    let orientation = if is_horiz { Orientation::Horizontal } else { Orientation::Vertical };
    rsx! {
        div {
            role: "toolbar",
            aria_label: props.aria_label,
            aria_orientation: orientation.as_str(),
            "data-slot": "toolbar",
            "data-orientation": orientation.as_str(),
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Button`].
#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    /// Zero-based position inside the parent [`Root`].
    pub index: usize,
    /// Disables this toolbar button.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Click activation callback.
    #[props(default)]
    pub on_click: Callback<MouseEvent>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Button content.
    pub children: Element,
}

/// Action button participating in toolbar roving tabindex.
#[component]
pub fn Button(props: ButtonProps) -> Element {
    let ctx = use_context::<ToolbarCtx>();
    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let btn_id_sig = use_signal(|| ctx.roving.item_id(props.index));
    use_sync_explicit_id(btn_id_sig, &props.attributes);
    let btn_id = btn_id_sig.read().clone();
    ctx.roving.register(props.index, btn_id.clone(), is_disabled);
    let tab_index = if ctx.roving.is_tab_stop(props.index) { 0 } else { -1 };
    let merged =
        merge_attributes(vec![vec![Attribute::new("id", btn_id, None, false)], props.attributes]);

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "toolbar-button",
            "data-disabled": data_flag(is_disabled),
            onmounted: move |evt| ctx.roving.register_mounted(props.index, evt.data()),
            onfocus: move |_| ctx.roving.set_focused(props.index),
            onclick: move |evt| {
                if !is_disabled {
                    props.on_click.call(evt);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let horiz = *ctx.horizontal.peek();
                let should_loop = (ctx.roving_loop)();
                match evt.key() {
                    Key::Named(NamedKey::ArrowRight) if horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, 1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowLeft) if horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, -1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowDown) if !horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, 1, should_loop);
                    }
                    Key::Named(NamedKey::ArrowUp) if !horiz => {
                        evt.prevent_default();
                        ctx.roving.focus_move(props.index, -1, should_loop);
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        ctx.roving.focus_first();
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        ctx.roving.focus_last();
                    }
                    _ => {}
                }
            },
            ..merged,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Overrides orientation (`true` = horizontal, `false` = vertical); defaults perpendicular to toolbar.
    #[props(default)]
    pub horizontal: Option<bool>,
    /// Marks the separator purely decorative (`role="none"`) when `true`.
    #[props(default = true)]
    pub decorative: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual/semantic divider oriented perpendicular to the parent toolbar by default.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let ctx = use_context::<ToolbarCtx>();
    let is_horiz = props.horizontal.unwrap_or_else(|| !*ctx.horizontal.read());
    let orientation = if is_horiz { "horizontal" } else { "vertical" };
    rsx! {
        div {
            role: if props.decorative { "none" } else { "separator" },
            aria_orientation: (!props.decorative).then_some(orientation),
            "data-slot": "toolbar-separator",
            "data-orientation": orientation,
            ..props.attributes,
        }
    }
}
