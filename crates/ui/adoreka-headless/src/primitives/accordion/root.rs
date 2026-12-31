//! `Accordion::Root` container and state provider.

use dioxus::prelude::*;

use super::context::{AccordionChangeReason, AccordionContext};
use super::data_attrs;
use crate::core::events::{ChangeEventDetails, push_flag_attr};
use crate::core::{Orientation, aria_bool, merge_attributes, use_controlled, use_roving_state};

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
    /// Backward-compatibility alias for `multiple`.
    #[props(default)]
    pub allow_multiple_open: ReadSignal<bool>,
    /// Allows closing the last open item in single mode (default `true`).
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub collapsible: ReadSignal<bool>,
    /// Backward-compatibility flag selecting horizontal navigation orientation.
    #[props(default)]
    pub horizontal: ReadSignal<bool>,
    /// Wraps keyboard roving focus at ends when `true`.
    #[props(default = ReadSignal::new(Signal::new(true)))]
    pub roving_loop: ReadSignal<bool>,
    /// Disables interaction across all items.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Keeps closed panels mounted in the DOM (ignored if `hidden_until_found` is `true`).
    #[props(default)]
    pub keep_mounted: ReadSignal<bool>,
    /// Renders `hidden="until-found"` on closed panels for browser find-in-page and SEO.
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

/// Top-level accordion container coordinating expanded values and roving focus.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value_memo, set_value) =
        use_controlled(props.value, props.default_value.clone(), Callback::new(|_| {}));
    let roving = use_roving_state(0);
    let item_counter = use_signal(|| 0usize);

    let ctx = AccordionContext {
        value: value_memo,
        set_value,
        multiple: props.multiple,
        allow_multiple_open: props.allow_multiple_open,
        collapsible: props.collapsible,
        disabled: props.disabled,
        keep_mounted: props.keep_mounted,
        hidden_until_found: props.hidden_until_found,
        horizontal: props.horizontal,
        orientation: props.orientation,
        roving_loop: props.roving_loop,
        roving,
        on_value_change: props.on_value_change,
        item_counter,
    };
    use_context_provider(|| ctx);

    let is_disabled = (props.disabled)();
    let mut base = vec![
        Attribute::new("data-slot", "accordion", None, false),
        Attribute::new(data_attrs::ORIENTATION, ctx.effective_orientation().as_str(), None, false),
        Attribute::new(data_attrs::DISABLED, aria_bool(is_disabled), None, false),
    ];
    push_flag_attr(&mut base, data_attrs::DISABLED, is_disabled);
    let merged = merge_attributes(vec![base, props.attributes]);

    rsx! {
        div { ..merged, {props.children} }
    }
}
