//! Semantic `<fieldset>` and `<legend>` grouping primitives.

use dioxus::prelude::*;

use crate::core::data_flag;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Disables every nested form control.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Legend`] and form controls.
    pub children: Element,
}

/// Semantic `<fieldset>` container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let is_disabled = (props.disabled)();
    rsx! {
        fieldset {
            disabled: is_disabled,
            "data-slot": "fieldset",
            "data-disabled": data_flag(is_disabled),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Legend`].
#[derive(Props, Clone, PartialEq)]
pub struct LegendProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Legend title.
    pub children: Element,
}

/// Accessible `<legend>` caption for the parent [`Root`].
#[component]
pub fn Legend(props: LegendProps) -> Element {
    rsx! {
        legend {
            "data-slot": "fieldset-legend",
            ..props.attributes,
            {props.children}
        }
    }
}
