//! Accessible multi-step questionnaire and survey primitives preserving answers across steps.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

mod navigation;

use crate::core::{
    RovingState, aria_bool, data_flag, use_controlled, use_roving_state, use_unique_id,
};

pub use navigation::{
    Description, DescriptionProps, Header, HeaderProps, Navigation, NavigationProps, Next,
    NextProps, Prev, PrevProps, Progress, ProgressProps, Step, StepProps, Submit, SubmitProps,
    Title, TitleProps,
};

/// Toggles `option` inside `selected` in single- or multi-choice mode.
pub fn toggle_answer(selected: &[String], option: &str, multiple: bool) -> Vec<String> {
    if !multiple {
        return vec![option.to_string()];
    }
    let mut next = selected.to_vec();
    if let Some(pos) = next.iter().position(|s| s == option) {
        next.remove(pos);
    } else {
        next.push(option.to_string());
    }
    next
}

#[derive(Clone, Copy)]
pub(super) struct QuestionnaireCtx {
    pub step: Memo<usize>,
    pub set_step: Callback<usize>,
    pub total_steps: Signal<usize>,
    answers: Signal<HashMap<String, Vec<String>>>,
    on_answers_change: Callback<HashMap<String, Vec<String>>>,
}

/// Public handle returned by [`use_questionnaire`] for inspecting and updating survey state.
#[derive(Clone, Copy)]
pub struct QuestionnaireHandle(QuestionnaireCtx);

impl QuestionnaireHandle {
    /// Returns the active zero-based step index.
    pub fn step(&self) -> usize {
        (self.0.step)()
    }

    /// Returns the total number of steps (`>= 1`).
    pub fn total_steps(&self) -> usize {
        (*self.0.total_steps.read()).max(1)
    }

    /// Updates the active step index (clamped to valid bounds).
    pub fn set_step(&self, step: usize) {
        let max_idx = self.total_steps().saturating_sub(1);
        self.0.set_step.call(step.min(max_idx));
    }

    /// Returns a cloned snapshot of all persisted answers keyed by question name.
    pub fn answers(&self) -> HashMap<String, Vec<String>> {
        self.0.answers.read().clone()
    }

    /// Returns the stored answer values for `key`, if present.
    pub fn answer(&self, key: &str) -> Option<Vec<String>> {
        self.0.answers.read().get(key).cloned()
    }

    /// Sets the answer values for `key` and notifies `on_answers_change`.
    pub fn set_answer(&self, key: impl Into<String>, values: Vec<String>) {
        let mut answers = self.0.answers;
        let snapshot = {
            let mut map = answers.write();
            map.insert(key.into(), values);
            map.clone()
        };
        self.0.on_answers_change.call(snapshot);
    }
}

/// Accesses the enclosing questionnaire state handle, if mounted inside [`Root`].
pub fn use_questionnaire() -> Option<QuestionnaireHandle> {
    try_use_context::<QuestionnaireCtx>().map(QuestionnaireHandle)
}

#[derive(Clone, Copy)]
pub(super) struct StepCtx {
    pub index: Signal<usize>,
}

#[derive(Clone)]
struct QuestionCtx {
    key: Signal<String>,
    multiple: Signal<bool>,
    fallback: Signal<Vec<String>>,
    roving: RovingState,
    next_opt: Rc<Cell<usize>>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled current step index.
    pub step: ReadSignal<Option<usize>>,
    /// Default step index when uncontrolled.
    #[props(default = 0)]
    pub default_step: usize,
    /// Total number of questionnaire steps (`>= 1`).
    #[props(default = 1)]
    pub total_steps: usize,
    /// Callback fired when step changes.
    #[props(default)]
    pub on_step_change: Callback<usize>,
    /// Callback fired whenever persisted answers change.
    #[props(default)]
    pub on_answers_change: Callback<HashMap<String, Vec<String>>>,
    /// Callback fired once when submitted.
    #[props(default)]
    pub on_submit: Callback<()>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Questionnaire children.
    pub children: Element,
}

/// Top-level questionnaire coordinator (`<form>`).
#[component]
pub fn Root(props: RootProps) -> Element {
    let total_prop = props.total_steps.max(1);
    let mut total_steps = use_signal(|| total_prop);
    use_effect(use_reactive!(|(total_prop,)| {
        if *total_steps.peek() != total_prop {
            total_steps.set(total_prop);
        }
    }));
    let (step, set_step) =
        use_controlled(props.step, props.default_step.min(total_prop - 1), props.on_step_change);
    let answers = use_signal(HashMap::<String, Vec<String>>::new);
    use_context_provider(|| QuestionnaireCtx {
        step,
        set_step,
        total_steps,
        answers,
        on_answers_change: props.on_answers_change,
    });
    rsx! {
        form {
            "data-slot": "questionnaire",
            onsubmit: move |evt| {
                evt.prevent_default();
                props.on_submit.call(());
            },
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Question`].
#[derive(Props, Clone, PartialEq)]
pub struct QuestionProps {
    /// Optional stable answer key (defaults to a unique auto-generated key scoped to the step).
    #[props(default)]
    pub name: Option<String>,
    /// Allows selecting multiple answers when `true`.
    #[props(default = false)]
    pub multiple: bool,
    /// Initial selected options.
    #[props(default)]
    pub default_value: Vec<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Question prompt and [`OptionItem`] children.
    pub children: Element,
}

/// Question group (`role="group"` or `role="radiogroup"`) with persisted cross-step answers.
#[component]
pub fn Question(props: QuestionProps) -> Element {
    let step_ctx = try_use_context::<StepCtx>();
    let auto_id = use_unique_id();
    let name_init = props.name.clone();
    let mult_prop = props.multiple;
    let mut key = use_signal(move || {
        name_init.unwrap_or_else(|| {
            let s = step_ctx.map_or(0, |sc| *sc.index.read());
            format!("step-{s}-{}", auto_id.peek())
        })
    });
    let mut multiple = use_signal(|| mult_prop);
    use_effect(use_reactive!(|(mult_prop,)| {
        if *multiple.peek() != mult_prop {
            multiple.set(mult_prop);
        }
    }));
    let name_fx = props.name;
    use_effect(move || {
        let next_key = name_fx.clone().unwrap_or_else(|| {
            let s = step_ctx.map_or(0, |sc| *sc.index.read());
            format!("step-{s}-{}", auto_id.read())
        });
        if *key.peek() != next_key {
            key.set(next_key);
        }
    });
    let fallback = use_signal(|| props.default_value);
    let roving = use_roving_state(0);
    let next_opt = use_hook(|| Rc::new(Cell::new(0usize)));
    use_context_provider(|| QuestionCtx { key, multiple, fallback, roving, next_opt });
    rsx! {
        div {
            role: if mult_prop { "group" } else { "radiogroup" },
            "data-slot": "questionnaire-question",
            ..props.attributes,
            {props.children}
        }
    }
}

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

fn handle_option_keydown(qctx: &QuestionCtx, opt_idx: usize, evt: &KeyboardEvent) {
    if *qctx.multiple.peek() {
        return;
    }
    match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => {
            evt.prevent_default();
            qctx.roving.focus_move(opt_idx, 1, true);
        }
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => {
            evt.prevent_default();
            qctx.roving.focus_move(opt_idx, -1, true);
        }
        Key::Named(NamedKey::Home) => {
            evt.prevent_default();
            qctx.roving.focus_first();
        }
        Key::Named(NamedKey::End) => {
            evt.prevent_default();
            qctx.roving.focus_last();
        }
        _ => {}
    }
}

/// Selectable answer button (`role="checkbox"` or `role="radio"`).
#[component]
pub fn OptionItem(props: OptionProps) -> Element {
    let mut qctx = use_context::<QuestionCtx>();
    let root_ctx = try_use_context::<QuestionnaireCtx>();
    let opt_idx = use_hook(|| {
        let i = qctx.next_opt.get();
        qctx.next_opt.set(i.saturating_add(1));
        i
    });
    let opt_id = qctx.roving.item_id(opt_idx);
    let is_multiple = *qctx.multiple.read();
    qctx.roving.register(opt_idx, opt_id.clone(), false);
    let cur_key = qctx.key.read().clone();
    let is_selected = root_ctx
        .and_then(|r| r.answers.read().get(&cur_key).map(|v| v.contains(&props.value)))
        .unwrap_or_else(|| qctx.fallback.read().contains(&props.value));
    let val = props.value.clone();
    let tab_index = if is_multiple {
        None
    } else if qctx.roving.is_tab_stop(opt_idx) {
        Some("0")
    } else {
        Some("-1")
    };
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
                let (k, mult) = (qctx.key.peek().clone(), *qctx.multiple.peek());
                if let Some(mut root) = root_ctx {
                    let cur = root
                        .answers
                        .read()
                        .get(&k)
                        .cloned()
                        .unwrap_or_else(|| qctx.fallback.read().clone());
                    let next = toggle_answer(&cur, &val, mult);
                    let snap = {
                        let mut map = root.answers.write();
                        map.insert(k, next);
                        map.clone()
                    };
                    root.on_answers_change.call(snap);
                } else {
                    let next = toggle_answer(&qctx.fallback.read(), &val, mult);
                    qctx.fallback.set(next);
                }
            },
            onkeydown: move |evt: KeyboardEvent| handle_option_keydown(&qctx_key, opt_idx, &evt),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Alias matching upstream naming (`Questionnaire::Option`).
pub use OptionItem as Option;
