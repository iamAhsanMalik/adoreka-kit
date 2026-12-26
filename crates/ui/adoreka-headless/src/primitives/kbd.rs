//! Semantic keyboard shortcut keycap primitives (`<kbd>`).

use dioxus::prelude::*;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Additional HTML attributes applied to `<kbd>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Keycap text (e.g. `"Ctrl"`, `"K"`).
    pub children: Element,
}

/// Single semantic keyboard keycap (`<kbd>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    rsx! {
        kbd {
            "data-slot": "kbd",
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Group`].
#[derive(Props, Clone, PartialEq)]
pub struct GroupProps {
    /// Additional HTML attributes applied to the group wrapper.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Root`] keycaps.
    pub children: Element,
}

/// Inline grouping container for multi-key shortcuts.
#[component]
pub fn Group(props: GroupProps) -> Element {
    rsx! {
        kbd {
            "data-slot": "kbd-group",
            ..props.attributes,
            {props.children}
        }
    }
}
