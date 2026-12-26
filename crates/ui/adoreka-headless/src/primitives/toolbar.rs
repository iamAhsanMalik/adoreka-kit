//! Accessible toolbar primitive with roving-tabindex keyboard navigation (`role="toolbar"`).

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{Orientation, data_flag, roving_next_index};

#[derive(Clone, Copy)]
struct ToolbarCtx {
    disabled: ReadSignal<bool>,
    horizontal: ReadSignal<bool>,
    focused_index: Signal<usize>,
    item_count: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Disables all controls inside the toolbar.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Horizontal navigation when `true`, vertical when `false`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub horizontal: ReadSignal<bool>,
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
    let focused_index = use_signal(|| 0usize);
    let item_count = use_signal(|| 0usize);
    use_context_provider(|| ToolbarCtx {
        disabled: props.disabled,
        horizontal: props.horizontal,
        focused_index,
        item_count,
    });

    let orientation =
        if (props.horizontal)() { Orientation::Horizontal } else { Orientation::Vertical };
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
    let mut ctx = use_context::<ToolbarCtx>();
    use_hook(move || {
        let next = (*ctx.item_count.peek()).max(props.index + 1);
        ctx.item_count.set(next);
    });

    let is_disabled = (ctx.disabled)() || (props.disabled)();
    let tab_index = if *ctx.focused_index.read() == props.index { 0 } else { -1 };

    rsx! {
        button {
            r#type: "button",
            disabled: is_disabled,
            tabindex: "{tab_index}",
            "data-slot": "toolbar-button",
            "data-disabled": data_flag(is_disabled),
            onfocus: move |_| ctx.focused_index.set(props.index),
            onclick: move |evt| {
                if !is_disabled {
                    props.on_click.call(evt);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let count = *ctx.item_count.read();
                let horiz = (ctx.horizontal)();
                let next = match evt.key() {
                    Key::Named(NamedKey::ArrowRight) if horiz => {
                        Some(roving_next_index(props.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowLeft) if horiz => {
                        Some(roving_next_index(props.index, count, -1, true))
                    }
                    Key::Named(NamedKey::ArrowDown) if !horiz => {
                        Some(roving_next_index(props.index, count, 1, true))
                    }
                    Key::Named(NamedKey::ArrowUp) if !horiz => {
                        Some(roving_next_index(props.index, count, -1, true))
                    }
                    Key::Named(NamedKey::Home) => Some(0),
                    Key::Named(NamedKey::End) => Some(count.saturating_sub(1)),
                    _ => None,
                };
                if let Some(target) = next {
                    evt.prevent_default();
                    ctx.focused_index.set(target);
                }
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Separator`].
#[derive(Props, Clone, PartialEq)]
pub struct SeparatorProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Visual/semantic divider oriented perpendicular to the parent toolbar.
#[component]
pub fn Separator(props: SeparatorProps) -> Element {
    let ctx = use_context::<ToolbarCtx>();
    let orientation = if (ctx.horizontal)() { "vertical" } else { "horizontal" };
    rsx! {
        div {
            role: "separator",
            aria_orientation: orientation,
            "data-slot": "toolbar-separator",
            "data-orientation": orientation,
            ..props.attributes,
        }
    }
}
