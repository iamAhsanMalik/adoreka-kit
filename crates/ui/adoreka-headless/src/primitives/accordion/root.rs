//! `Accordion::Root` container and state provider.

use dioxus::prelude::*;

use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{Orientation, merge_attributes, use_controlled};

use super::context::{AccordionChangeReason, AccordionContext};
use super::data_attrs;

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled list of expanded item values.
    #[props(default)]
    pub value: ReadSignal<Option<Vec<String>>>,
    /// Initial expanded item values in uncontrolled mode.
    #[props(default)]
    pub default_value: Vec<String>,
    /// Fired when expanded values change; call `details.cancel()` to veto.
    #[props(default)]
    pub on_value_change: Callback<(Vec<String>, ChangeEventDetails<AccordionChangeReason>)>,
    /// Allows multiple items open simultaneously (default `false`).
    #[props(default)]
    pub multiple: ReadSignal<bool>,
    /// Allows closing the last open item in single mode (default `true`; Rust bonus).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub collapsible: ReadSignal<bool>,
    /// Disables interaction across all items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Keeps closed panels mounted in the DOM (ignored if `hidden_until_found` is `true`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Renders `hidden="until-found"` on closed panels for browser Ctrl+F & SEO.
    #[props(default)]
    pub hidden_until_found: ReadSignal<bool>,
    /// Orientation emitted as `data-orientation` (defaults to `Vertical`).
    #[props(default = ReadSignal::new(Signal::new(Orientation::Vertical)))]
    pub orientation: ReadSignal<Orientation>,
    /// Additional HTML attributes merged onto the root `<div>`.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Item`] elements.
    pub children: Element,
}

/// Top-level accordion container coordinating expanded values.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value_memo, set_value) =
        use_controlled(props.value, props.default_value.clone(), Callback::new(|_| {}));
    let ctx = AccordionContext::new(
        value_memo,
        set_value,
        props.multiple,
        props.collapsible,
        props.disabled,
        props.keep_mounted,
        props.hidden_until_found,
        props.orientation,
        props.on_value_change,
        use_signal(|| 0usize),
    );
    use_context_provider(|| ctx);

    let mut base = vec![
        Attribute::new("data-slot", "accordion", None, false),
        Attribute::new(data_attrs::ORIENTATION, (props.orientation)().as_str(), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::DISABLED, (props.disabled)());
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div {
            ..merged,
            {props.children}
        }
    }
}
