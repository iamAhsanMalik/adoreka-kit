//! Pure-Rust line diff computation and accessible diff viewer primitives.

mod algorithm;

use dioxus::prelude::*;

use crate::core::use_controlled;

pub use algorithm::{DiffLine, DiffLineKind, compute_line_diff};

/// Display mode for diff rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffMode {
    /// Single-column unified diff.
    #[default]
    Unified,
    /// Side-by-side split diff.
    Split,
}

impl DiffMode {
    /// Returns the `data-mode` attribute token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Unified => "unified",
            Self::Split => "split",
        }
    }
}

#[derive(Clone, Copy)]
struct DiffCtx {
    mode: Memo<DiffMode>,
    set_mode: Callback<DiffMode>,
    added: Signal<usize>,
    removed: Signal<usize>,
}

/// Props for [`Root`].
#[derive(Props, Clone, PartialEq)]
pub struct RootProps {
    /// Original source text.
    #[props(default)]
    pub original: String,
    /// Modified source text.
    #[props(default)]
    pub modified: String,
    /// Controlled display mode.
    pub mode: ReadSignal<Option<DiffMode>>,
    /// Default display mode when uncontrolled.
    #[props(default)]
    pub default_mode: DiffMode,
    /// Callback fired when mode changes.
    #[props(default)]
    pub on_mode_change: Callback<DiffMode>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Optional header/body slots.
    #[props(default)]
    pub children: Element,
}

/// Top-level diff viewer container.
#[component]
pub fn Root(props: RootProps) -> Element {
    let (mode, set_mode) = use_controlled(props.mode, props.default_mode, props.on_mode_change);
    let orig_prop = props.original;
    let mod_prop = props.modified;
    let mut original_sig = use_signal(|| orig_prop.clone());
    let mut modified_sig = use_signal(|| mod_prop.clone());
    use_effect(use_reactive!(|(orig_prop, mod_prop)| {
        if *original_sig.peek() != orig_prop {
            original_sig.set(orig_prop.clone());
        }
        if *modified_sig.peek() != mod_prop {
            modified_sig.set(mod_prop.clone());
        }
    }));
    let counts = use_memo(move || {
        let lines = compute_line_diff(&original_sig.read(), &modified_sig.read());
        let added = lines.iter().filter(|l| l.kind == DiffLineKind::Added).count();
        let removed = lines.iter().filter(|l| l.kind == DiffLineKind::Removed).count();
        (added, removed)
    });
    let (init_added, init_removed) = *counts.peek();
    let mut added_sig = use_signal(|| init_added);
    let mut removed_sig = use_signal(|| init_removed);
    use_effect(move || {
        let (a, r) = *counts.read();
        if *added_sig.peek() != a {
            added_sig.set(a);
        }
        if *removed_sig.peek() != r {
            removed_sig.set(r);
        }
    });
    use_context_provider(|| DiffCtx { mode, set_mode, added: added_sig, removed: removed_sig });
    rsx! {
        section {
            aria_label: "Code diff",
            "data-slot": "diff",
            "data-mode": mode().as_str(),
            ..props.attributes,
            {props.children}
        }
    }
}

/// Props for [`Header`].
#[derive(Props, Clone, PartialEq)]
pub struct HeaderProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Header controls.
    pub children: Element,
}

/// Header toolbar above the diff body.
#[component]
pub fn Header(props: HeaderProps) -> Element {
    rsx! { div { "data-slot": "diff-header", ..props.attributes, {props.children} } }
}

/// Props for [`Title`].
#[derive(Props, Clone, PartialEq)]
pub struct TitleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// Title text.
    pub children: Element,
}

/// File path or comparison label inside [`Header`].
#[component]
pub fn Title(props: TitleProps) -> Element {
    rsx! { span { "data-slot": "diff-title", ..props.attributes, {props.children} } }
}

/// Props for [`Stats`].
#[derive(Props, Clone, PartialEq)]
pub struct StatsProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Renders `+added -removed` line counts.
#[component]
pub fn Stats(props: StatsProps) -> Element {
    let ctx = use_context::<DiffCtx>();
    let added = *ctx.added.read();
    let removed = *ctx.removed.read();
    rsx! {
        span {
            "data-slot": "diff-stats",
            aria_label: "{added} additions, {removed} deletions",
            ..props.attributes,
            "+{added} -{removed}"
        }
    }
}

/// Props for [`ModeToggle`].
#[derive(Props, Clone, PartialEq)]
pub struct ModeToggleProps {
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Button switching between unified and split diff modes.
#[component]
pub fn ModeToggle(props: ModeToggleProps) -> Element {
    let ctx = use_context::<DiffCtx>();
    let cur = (ctx.mode)();
    let next = if cur == DiffMode::Unified { DiffMode::Split } else { DiffMode::Unified };
    rsx! {
        button {
            r#type: "button",
            "data-slot": "diff-mode-toggle",
            onclick: move |_| ctx.set_mode.call(next),
            ..props.attributes,
            "{next.as_str()}"
        }
    }
}

/// Props for [`Body`].
#[derive(Props, Clone, PartialEq)]
pub struct BodyProps {
    /// Precomputed diff lines.
    pub lines: Vec<DiffLine>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

/// Accessible diff output body rendering line prefixes and content.
#[component]
pub fn Body(props: BodyProps) -> Element {
    rsx! {
        div {
            role: "region",
            aria_label: "Diff lines",
            "data-slot": "diff-body",
            ..props.attributes,
            for (idx, line) in props.lines.iter().enumerate() {
                div {
                    key: "{idx}",
                    "data-slot": "diff-line",
                    "data-kind": line.kind.as_str(),
                    span { aria_hidden: "true", "{line.kind.prefix()}" }
                    if let Some(prefix) = line.kind.aria_prefix() {
                        span { style: "position:absolute;width:1px;height:1px;overflow:hidden;", "{prefix}: " }
                    }
                    code { "{line.text}" }
                }
            }
        }
    }
}
