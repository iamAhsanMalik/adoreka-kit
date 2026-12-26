//! Pure-Rust line diff computation and accessible diff viewer primitives.

use dioxus::prelude::*;

use crate::core::use_controlled;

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

/// Classification of a single diff line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    /// Unchanged context line.
    Context,
    /// Line present only in the modified text.
    Added,
    /// Line removed from the original text.
    Removed,
}

impl DiffLineKind {
    /// Returns the `data-kind` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Added => "added",
            Self::Removed => "removed",
        }
    }

    /// Returns the printable unified diff marker (`' '`, `'+'`, `'-'`).
    pub const fn prefix(&self) -> char {
        match self {
            Self::Context => ' ',
            Self::Added => '+',
            Self::Removed => '-',
        }
    }

    /// Returns the screen-reader prefix description for changed lines.
    pub const fn aria_prefix(&self) -> Option<&'static str> {
        match self {
            Self::Context => None,
            Self::Added => Some("Added"),
            Self::Removed => Some("Removed"),
        }
    }
}

/// Single output row emitted by [`compute_line_diff`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    /// Change classification.
    pub kind: DiffLineKind,
    /// One-based line number in original text, if present.
    pub old_line: Option<usize>,
    /// One-based line number in modified text, if present.
    pub new_line: Option<usize>,
    /// Line contents without trailing newline.
    pub text: String,
}

/// Computes a deterministic line-by-line LCS diff between `original` and `modified`.
pub fn compute_line_diff(original: &str, modified: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = original.lines().collect();
    let b: Vec<&str> = modified.lines().collect();
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] =
                if a[i] == b[j] { dp[i + 1][j + 1] + 1 } else { dp[i + 1][j].max(dp[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0usize, 0usize);
    let mut out = Vec::with_capacity(n + m);
    while i < n && j < m {
        if a[i] == b[j] {
            out.push(DiffLine {
                kind: DiffLineKind::Context,
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: a[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(i + 1),
                new_line: None,
                text: a[i].to_string(),
            });
            i += 1;
        } else {
            out.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(j + 1),
                text: b[j].to_string(),
            });
            j += 1;
        }
    }
    while i < n {
        out.push(DiffLine {
            kind: DiffLineKind::Removed,
            old_line: Some(i + 1),
            new_line: None,
            text: a[i].to_string(),
        });
        i += 1;
    }
    while j < m {
        out.push(DiffLine {
            kind: DiffLineKind::Added,
            old_line: None,
            new_line: Some(j + 1),
            text: b[j].to_string(),
        });
        j += 1;
    }
    out
}

#[derive(Clone, Copy)]
struct DiffCtx {
    mode: Memo<DiffMode>,
    set_mode: Callback<DiffMode>,
    added: usize,
    removed: usize,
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
    let lines = compute_line_diff(&props.original, &props.modified);
    let added = lines.iter().filter(|l| l.kind == DiffLineKind::Added).count();
    let removed = lines.iter().filter(|l| l.kind == DiffLineKind::Removed).count();
    use_context_provider(|| DiffCtx { mode, set_mode, added, removed });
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
    rsx! {
        span {
            "data-slot": "diff-stats",
            aria_label: "{ctx.added} additions, {ctx.removed} deletions",
            ..props.attributes,
            "+{ctx.added} -{ctx.removed}"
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
