//! Lightweight text/code editor primitives with line gutter and cursor summary helpers.

use dioxus::prelude::*;

use crate::core::use_controlled;

/// Returns the number of logical lines in `text` (minimum `1`).
pub fn count_lines(text: &str) -> usize {
    if text.is_empty() { 1 } else { text.bytes().filter(|b| *b == b'\n').count() + 1 }
}

/// Returns the 1-based `(line, column)` position at the end of `text`.
pub fn end_line_col(text: &str) -> (usize, usize) {
    let line = count_lines(text);
    let col = text.rsplit('\n').next().map_or(1, |last| last.chars().count() + 1);
    (line, col)
}

#[derive(Clone, Copy)]
struct EditorCtx {
    value: Memo<String>,
    set_value: Callback<String>,
    read_only: Signal<bool>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Controlled text value.
    pub value: ReadSignal<Option<String>>,
    /// Default text when uncontrolled.
    #[props(default)]
    pub default_value: String,
    /// Disables editing while keeping text selectable.
    #[props(default = false)]
    pub read_only: bool,
    /// Callback invoked on input changes.
    #[props(default)]
    pub on_value_change: Callback<String>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Toolbar`], [`Body`], and [`Status`] elements.
    pub children: Element,
}

/// Top-level editor shell container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (value, set_value) =
        use_controlled(props.value, props.default_value, props.on_value_change);
    let ro_prop = props.read_only;
    let mut read_only = use_signal(|| ro_prop);
    use_effect(use_reactive!(|(ro_prop,)| {
        if *read_only.peek() != ro_prop {
            read_only.set(ro_prop);
        }
    }));
    use_context_provider(|| EditorCtx { value, set_value, read_only });
    rsx! { div { "data-slot": "editor", ..props.attributes, {props.children} } }
}

/// Props for [`Toolbar`].
#[derive(Props, Clone, PartialEq)]
pub struct ToolbarProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Toolbar actions.
    pub children: Element,
}

/// Editor action toolbar (`role="toolbar"`).
#[component]
pub fn Toolbar(props: ToolbarProps) -> Element {
    rsx! { div { role: "toolbar", aria_label: "Editor toolbar", "data-slot": "editor-toolbar", ..props.attributes, {props.children} } }
}

/// Props for [`Body`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Child [`Gutter`] and [`Input`].
    pub children: Element,
}

/// Flex/grid container aligning [`Gutter`] alongside [`Input`].
#[component]
pub fn Body(props: BodyProps) -> Element {
    rsx! { div { "data-slot": "editor-body", ..props.attributes, {props.children} } }
}

/// Props for [`Gutter`].
#[derive(Props, Clone, PartialEq)]
pub struct GutterProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Decorative line-number gutter (`aria-hidden="true"`).
#[component]
pub fn Gutter(props: GutterProps) -> Element {
    let ctx = use_context::<EditorCtx>();
    let line_count = use_memo(move || count_lines(&ctx.value.read()));
    let total = line_count();
    rsx! {
        div {
            aria_hidden: "true",
            "data-slot": "editor-gutter",
            ..props.attributes,
            for n in 1..=total {
                span { key: "{n}", "data-slot": "editor-line-number", "{n}" }
            }
        }
    }
}

/// Props for [`Input`].
#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Accessible textarea label.
    #[props(default = "Code editor".to_string())]
    pub aria_label: String,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible multi-line `<textarea>` editor surface.
#[component]
pub fn Input(props: InputProps) -> Element {
    let ctx = use_context::<EditorCtx>();
    let text = ctx.value.read().clone();
    rsx! {
        textarea {
            aria_label: "{props.aria_label}",
            readonly: *ctx.read_only.read(),
            value: "{text}",
            spellcheck: "false",
            "data-slot": "editor-input",
            oninput: move |evt| ctx.set_value.call(evt.value()),
            ..props.attributes,
        }
    }
}

/// Props for [`Status`].
#[derive(Props, Clone, PartialEq)]
pub struct StatusProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Displays current end-of-buffer line/column summary without live-region spam on keystrokes.
#[component]
pub fn Status(props: StatusProps) -> Element {
    let ctx = use_context::<EditorCtx>();
    let (ln, col) = end_line_col(&ctx.value.read());
    rsx! {
        div {
            "data-slot": "editor-status",
            ..props.attributes,
            "Ln {ln}, Col {col}"
        }
    }
}
