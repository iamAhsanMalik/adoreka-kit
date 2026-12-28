//! Root, Input, and Popup RSX components for `combobox` primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::{AttributeValue, use_drop};

fn use_sync_explicit_id(mut id_sig: Signal<String>, attrs: &[Attribute]) {
    let custom_id = attrs.iter().rev().find_map(|a| {
        if a.name == "id"
            && a.namespace.is_none()
            && let AttributeValue::Text(s) = &a.value
            && !s.is_empty()
        {
            Some(s.clone())
        } else {
            None
        }
    });
    let orig_id = use_hook(|| id_sig.peek().clone());
    let orig_drop = orig_id.clone();
    use_effect(use_reactive!(|(custom_id,)| {
        let target = custom_id.as_deref().unwrap_or(orig_id.as_str());
        if id_sig.peek().as_str() != target {
            id_sig.set(target.to_owned());
        }
    }));
    use_drop(move || {
        if id_sig.try_peek().is_ok_and(|cur| cur.as_str() != orig_drop.as_str())
            && let Ok(mut id) = id_sig.try_write()
        {
            id.clone_from(&orig_drop);
        }
    });
}

use super::context::{ComboboxBaseCtx, ComboboxValueCtx, fallback_label};
use crate::core::{
    ContentAlign, ContentSide, FloatingOptions, aria_bool, data_flag, merge_attributes,
    use_controlled, use_escape_layer, use_floating, use_outside_dismiss_when, use_roving_state,
    use_unique_id,
};

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps<T: Clone + PartialEq + 'static> {
    /// Controlled open state.
    pub open: ReadSignal<Option<bool>>,
    /// Default open state when uncontrolled.
    #[props(default = false)]
    pub default_open: bool,
    /// Controlled selected value (`Some(Some(v))` or `Some(None)` to clear).
    #[props(default)]
    pub value: ReadSignal<Option<Option<T>>>,
    /// Initial selected value when uncontrolled.
    #[props(default)]
    pub default_value: Option<T>,
    /// Disables the combobox input and selection.
    #[props(default)]
    pub disabled: ReadSignal<bool>,
    /// Callback fired when open state changes.
    #[props(default)]
    pub on_open_change: Callback<bool>,
    /// Callback fired when an option is selected.
    #[props(default)]
    pub on_value_change: Callback<T>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Input`] and [`Popup`] elements.
    pub children: Element,
}

/// Top-level combobox coordinator.
#[component]
pub fn Root<T: Clone + PartialEq + 'static>(props: RootProps<T>) -> Element {
    let (open, set_open) = use_controlled(props.open, props.default_open, props.on_open_change);
    let init_val = props.value.cloned().unwrap_or(props.default_value);
    let init_query = init_val.as_ref().and_then(fallback_label).unwrap_or_default();
    let mut query = use_signal(|| init_query);
    let mut selected = use_signal(|| init_val);
    let roving = use_roving_state(0);
    let root_id = use_unique_id();
    let input_id = use_unique_id();
    let popup_id = use_unique_id();
    let matched = use_signal(Vec::new);
    let pending_select = use_signal(|| None::<usize>);

    let controlled_val = props.value;
    use_effect(move || {
        if let Some(ext) = controlled_val.cloned()
            && *selected.peek() != ext
        {
            if let Some(lbl) = ext.as_ref().and_then(fallback_label) {
                query.set(lbl);
            }
            selected.set(ext);
        }
    });

    use_context_provider(|| ComboboxBaseCtx {
        open,
        set_open,
        disabled: props.disabled,
        query,
        roving,
        input_id,
        popup_id,
        matched,
        pending_select,
    });
    use_context_provider(|| ComboboxValueCtx { selected, on_change: props.on_value_change });
    use_outside_dismiss_when(root_id, open, move || {
        if open() {
            set_open.call(false);
        }
    });
    use_escape_layer(open, move || {
        if open() {
            set_open.call(false);
        }
    });

    let rid = root_id.read().clone();
    rsx! {
        div {
            id: "{rid}",
            "data-slot": "combobox",
            "data-state": if open() { "open" } else { "closed" },
            "data-disabled": data_flag((props.disabled)()),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Placeholder text.
    #[props(default)]
    pub placeholder: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Text input driving combobox filtering (`role="combobox"`, `aria-autocomplete="list"`).
#[component]
pub fn Input(props: InputProps) -> Element {
    let mut ctx = use_context::<ComboboxBaseCtx>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)();
    let iid = ctx.input_id.read().clone();
    let pid = ctx.popup_id.read().clone();
    let has_matches = !ctx.matched.read().is_empty();
    let active_id = ctx.focused_option_id();
    let val = ctx.query.read().clone();

    rsx! {
        input {
            id: "{iid}",
            r#type: "text",
            role: "combobox",
            aria_haspopup: "listbox",
            aria_autocomplete: "list",
            aria_expanded: aria_bool(is_open),
            aria_controls: "{pid}",
            aria_activedescendant: (is_open && has_matches).then_some(active_id),
            autocomplete: "off",
            spellcheck: "false",
            disabled: is_disabled,
            value: "{val}",
            placeholder: "{props.placeholder}",
            "data-slot": "combobox-input",
            "data-state": if is_open { "open" } else { "closed" },
            "data-disabled": data_flag(is_disabled),
            oninput: move |evt| {
                if !(ctx.disabled)() {
                    ctx.query.set(evt.value());
                    ctx.roving.set_focused(0);
                    ctx.set_open.call(true);
                }
            },
            onkeydown: move |evt: KeyboardEvent| {
                let mut matches = ctx.matched.peek().clone();
                matches.sort_unstable();
                let cur = *ctx.roving.focused_index.peek();
                match evt.key() {
                    Key::Named(NamedKey::ArrowDown) => {
                        evt.prevent_default();
                        ctx.set_open.call(true);
                        if !matches.is_empty() {
                            let pos = matches.iter().position(|&m| m == cur);
                            let next = pos.map_or(0, |p| (p + 1) % matches.len());
                            if let Some(&target) = matches.get(next) {
                                ctx.roving.set_focused(target);
                            }
                        }
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        evt.prevent_default();
                        if !(ctx.open)() {
                            ctx.set_open.call(true);
                        }
                        if !matches.is_empty() {
                            let pos = matches.iter().position(|&m| m == cur);
                            let next =
                                pos.filter(|&p| p > 0).map_or(matches.len() - 1, |p| p - 1);
                            if let Some(&target) = matches.get(next) {
                                ctx.roving.set_focused(target);
                            }
                        }
                    }
                    Key::Named(NamedKey::Home) => {
                        evt.prevent_default();
                        if let Some(&first) = matches.first() {
                            ctx.roving.set_focused(first);
                        }
                    }
                    Key::Named(NamedKey::End) => {
                        evt.prevent_default();
                        if let Some(&last) = matches.last() {
                            ctx.roving.set_focused(last);
                        }
                    }
                    Key::Named(NamedKey::Enter) if (ctx.open)() => {
                        evt.prevent_default();
                        let target = if matches.contains(&cur) {
                            Some(cur)
                        } else {
                            matches.first().copied()
                        };
                        ctx.pending_select.set(target);
                    }
                    _ => {}
                }
            },
            ..props.attributes,
        }
    }
}

/// Props for [`Popup`].
#[derive(Props, Clone, PartialEq)]
pub struct PopupProps {
    /// Preferred side relative to the input.
    #[props(default)]
    pub side: ContentSide,
    /// Alignment along the input axis.
    #[props(default = ContentAlign::Start)]
    pub align: ContentAlign,
    /// Offset gap between input and listbox popup in pixels.
    #[props(default = 6.0)]
    pub side_offset: f64,
    /// Automatically flip/shift within the viewport using `use_floating` on `wasm32`.
    #[props(default = true)]
    pub auto_position: bool,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`super::Item`] and [`super::Empty`] elements.
    pub children: Element,
}

/// Filtered listbox popup (`role="listbox"`).
#[component]
pub fn Popup(props: PopupProps) -> Element {
    let ctx = use_context::<ComboboxBaseCtx>();
    use_sync_explicit_id(ctx.popup_id, &props.attributes);
    let auto_pos_prop = props.auto_position;
    let mut auto_pos = use_signal(|| auto_pos_prop);
    use_effect(use_reactive!(|(auto_pos_prop,)| {
        if *auto_pos.peek() != auto_pos_prop {
            auto_pos.set(auto_pos_prop);
        }
    }));
    let float_open = use_memo(move || *auto_pos.read() && (ctx.open)());
    let floating = use_floating(
        float_open,
        ctx.input_id,
        ctx.popup_id,
        FloatingOptions {
            side: props.side,
            align: props.align,
            side_offset: props.side_offset,
            ..FloatingOptions::default()
        },
    );
    if !(ctx.open)() {
        return rsx! {};
    }
    let pid = ctx.popup_id.read().clone();
    let placement = if props.auto_position { floating.read().clone() } else { None };
    let (side_attr, align_attr, style_attr) = match placement {
        Some(pos) => (pos.side.as_str(), pos.align.as_str(), Some(pos.style)),
        None => (props.side.as_str(), props.align.as_str(), None),
    };
    let mut base_attrs = vec![Attribute::new("id", pid, None, false)];
    if let Some(st) = style_attr {
        base_attrs.push(Attribute::new("style", st, None, false));
    }
    let merged = merge_attributes(vec![base_attrs, props.attributes]);
    rsx! {
        div {
            role: "listbox",
            "data-slot": "combobox-popup",
            "data-state": "open",
            "data-side": side_attr,
            "data-align": align_attr,
            onpointerdown: move |evt| evt.prevent_default(),
            ..merged,
            {props.children}
        }
    }
}
