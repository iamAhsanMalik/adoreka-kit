//! Accessible multi-step questionnaire and survey primitives preserving answers across steps.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;

mod navigation;
mod option;

use crate::core::{RovingState, use_controlled, use_roving_state, use_unique_id};

pub use navigation::{
    Description, DescriptionProps, Header, HeaderProps, Navigation, NavigationProps, Next,
    NextProps, Prev, PrevProps, Progress, ProgressProps, Step, StepProps, Submit, SubmitProps,
    Title, TitleProps,
};
pub use option::{Option, OptionItem, OptionProps};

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
    pub title_id: Signal<Option<String>>,
    pub(super) answers: Signal<HashMap<String, Vec<String>>>,
    pub(super) on_answers_change: Signal<Callback<HashMap<String, Vec<String>>>>,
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
        (*self.0.on_answers_change.peek()).call(snapshot);
    }
}

/// Accesses the enclosing questionnaire state handle, if mounted inside [`Root`].
pub fn use_questionnaire() -> Option<QuestionnaireHandle> {
    try_use_context::<QuestionnaireCtx>().map(QuestionnaireHandle)
}

#[derive(Clone, Copy)]
pub(super) struct StepCtx {
    pub index: Signal<usize>,
    pub next_question: CopyValue<usize>,
    pub title_id: Signal<Option<String>>,
}

#[derive(Clone)]
pub(super) struct QuestionCtx {
    pub(super) key: Signal<String>,
    pub(super) multiple: Signal<bool>,
    pub(super) fallback: Signal<Vec<String>>,
    pub(super) roving: RovingState,
    pub(super) next_opt: Rc<Cell<usize>>,
    pub(super) option_values: CopyValue<HashMap<usize, String>>,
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
    let on_answers_prop = props.on_answers_change;
    let mut on_answers_change = use_signal(|| on_answers_prop);
    use_effect(use_reactive!(|(on_answers_prop,)| {
        on_answers_change.set(on_answers_prop);
    }));
    let (step, set_step) =
        use_controlled(props.step, props.default_step.min(total_prop - 1), props.on_step_change);
    let answers = use_signal(HashMap::<String, Vec<String>>::new);
    let title_id = use_signal(|| None::<String>);
    use_context_provider(|| QuestionnaireCtx {
        step,
        set_step,
        total_steps,
        title_id,
        answers,
        on_answers_change,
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
    /// Optional stable answer key (defaults to a deterministic key scoped to the step).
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

fn fallback_question_key(
    step_ctx: Option<StepCtx>,
    q_idx: Option<usize>,
    auto_id: Signal<String>,
) -> String {
    match (step_ctx, q_idx) {
        (Some(sc), Some(i)) => format!("step-{}-q-{i}", *sc.index.read()),
        _ => format!("step-0-{}", auto_id.read()),
    }
}

fn has_aria_label(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| a.name == "aria-label" || a.name == "aria-labelledby")
}

/// Question group (`role="group"` or `role="radiogroup"`) with persisted cross-step answers.
#[component]
pub fn Question(props: QuestionProps) -> Element {
    let root_ctx = try_use_context::<QuestionnaireCtx>();
    let step_ctx = try_use_context::<StepCtx>();
    let auto_id = use_unique_id();
    let q_idx = use_hook(|| {
        step_ctx.map(|mut sc| {
            let i = *sc.next_question.peek();
            sc.next_question.set(i.saturating_add(1));
            i
        })
    });
    let name_init = props.name.clone();
    let mult_prop = props.multiple;
    let mut key = use_signal(move || {
        name_init.unwrap_or_else(|| match (step_ctx, q_idx) {
            (Some(sc), Some(i)) => format!("step-{}-q-{i}", *sc.index.peek()),
            _ => format!("step-0-{}", auto_id.peek()),
        })
    });
    let mut multiple = use_signal(|| mult_prop);
    use_effect(use_reactive!(|(mult_prop,)| {
        if *multiple.peek() != mult_prop {
            multiple.set(mult_prop);
        }
    }));
    let name_prop = props.name;
    use_effect(use_reactive!(|(name_prop,)| {
        let next_key = name_prop.unwrap_or_else(|| fallback_question_key(step_ctx, q_idx, auto_id));
        if *key.peek() != next_key {
            key.set(next_key);
        }
    }));
    let fallback = use_signal(|| props.default_value);
    let roving = use_roving_state(0);
    let next_opt = use_hook(|| Rc::new(Cell::new(0usize)));
    let option_values = use_hook(|| CopyValue::new(HashMap::new()));
    use_context_provider(|| QuestionCtx {
        key,
        multiple,
        fallback,
        roving,
        next_opt,
        option_values,
    });
    let labelled_by = if !mult_prop && !has_aria_label(&props.attributes) {
        step_ctx
            .and_then(|sc| sc.title_id.read().clone())
            .or_else(|| root_ctx.and_then(|rc| rc.title_id.read().clone()))
    } else {
        None
    };
    rsx! {
        div {
            role: if mult_prop { "group" } else { "radiogroup" },
            aria_labelledby: labelled_by,
            "data-slot": "questionnaire-question",
            ..props.attributes,
            {props.children}
        }
    }
}
