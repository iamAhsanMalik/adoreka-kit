//! Selectable option items for [`super::Question`] groups.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;
use dioxus_vdom::use_drop;

use super::{QuestionCtx, QuestionnaireCtx, toggle_answer};
use crate::core::{aria_bool, data_flag};

/// Props for [`OptionItem`].
#[derive(Props, Clone, PartialEq)]
pub struct OptionProps {
    /// Answer value token.
    pub value: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Option label.
    pub children: Element,
}

fn select_option(root_ctx: Option<QuestionnaireCtx>, qctx: &QuestionCtx, val: &str) {
    let (k, mult) = (qctx.key.peek().clone(), *qctx.multiple.peek());
    if let Some(mut root) = root_ctx {
        let cur =
            root.answers.peek().get(&k).cloned().unwrap_or_else(|| qctx.fallback.peek().clone());
        let next = toggle_answer(&cur, val, mult);
        let snap = {
            let mut map = root.answers.write();
            map.insert(k, next);
            map.clone()
        };
        (*root.on_answers_change.peek()).call(snap);
    } else {
        let next = toggle_answer(&qctx.fallback.peek(), val, mult);
        let mut fb = qctx.fallback;
        fb.set(next);
    }
}

fn handle_option_keydown(
    root_ctx: Option<QuestionnaireCtx>,
    qctx: &QuestionCtx,
    opt_idx: usize,
    evt: &KeyboardEvent,
) {
    if *qctx.multiple.peek() {
        return;
    }
    let target = match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
            evt.prevent_default();
            Some(qctx.roving.focus_move(opt_idx, 1, true))
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
            evt.prevent_default();
            Some(qctx.roving.focus_move(opt_idx, -1, true))
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            Some(qctx.roving.focus_first())
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            Some(qctx.roving.focus_last())
        }
        _ => None,
    };
    if let Some(idx) = target
        && let Some(val) = qctx.option_values.try_peek().ok().and_then(|m| m.get(&idx).cloned())
    {
        select_option(root_ctx, qctx, &val);
    }
}

/// Selectable answer button (`role="checkbox"` or `role="radio"`).
#[component]
pub fn OptionItem(props: OptionProps) -> Element {
    let qctx = use_context::<QuestionCtx>();
    let root_ctx = try_use_context::<QuestionnaireCtx>();
    let opt_idx = use_hook(|| {
        let i = qctx.next_opt.get();
        qctx.next_opt.set(i.saturating_add(1));
        i
    });
    let opt_id = qctx.roving.item_id(opt_idx);
    let is_multiple = *qctx.multiple.read();
    qctx.roving.register(opt_idx, opt_id.clone(), false);

    let val_reg = props.value.clone();
    let mut opt_values = qctx.option_values;
    use_effect(use_reactive!(|(opt_idx, val_reg)| {
        if let Ok(mut map) = opt_values.try_write() {
            map.insert(opt_idx, val_reg);
        }
    }));
    use_drop(move || {
        if let Ok(mut map) = opt_values.try_write() {
            map.remove(&opt_idx);
        }
    });

    let cur_key = qctx.key.read().clone();
    let is_selected = root_ctx
        .and_then(|r| r.answers.read().get(&cur_key).map(|v| v.contains(&props.value)))
        .unwrap_or_else(|| qctx.fallback.read().contains(&props.value));
    let roving_sync = qctx.roving;
    use_effect(use_reactive!(|(is_selected, is_multiple, opt_idx)| {
        if is_selected && !is_multiple {
            roving_sync.set_focused(opt_idx);
        }
    }));

    let val = props.value.clone();
    let tab_index = if is_multiple {
        None
    } else if qctx.roving.is_tab_stop(opt_idx) {
        Some("0")
    } else {
        Some("-1")
    };
    let qctx_click = qctx.clone();
    let qctx_key = qctx.clone();
    let qctx_focus = qctx.clone();
    let qctx_mount = qctx.clone();
    rsx! {
        button {
            id: opt_id,
            r#type: "button",
            role: if is_multiple { "checkbox" } else { "radio" },
            aria_checked: aria_bool(is_selected),
            tabindex: tab_index,
            "data-slot": "questionnaire-option",
            "data-selected": data_flag(is_selected),
            onmounted: move |evt| qctx_mount.roving.register_mounted(opt_idx, evt.data()),
            onfocus: move |_| {
                if !*qctx_focus.multiple.peek() {
                    qctx_focus.roving.set_focused(opt_idx);
                }
            },
            onclick: move |_| {
                if !*qctx_click.multiple.peek() {
                    qctx_click.roving.set_focused(opt_idx);
                }
                select_option(root_ctx, &qctx_click, &val);
            },
            onkeydown: move |evt: KeyboardEvent| handle_option_keydown(root_ctx, &qctx_key, opt_idx, &evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Questionnaire::Option`).
pub use OptionItem as Option;
