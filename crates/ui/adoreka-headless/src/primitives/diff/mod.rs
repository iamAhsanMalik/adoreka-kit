//! Pure-Rust line diff computation and accessible unified + split diff viewer primitives.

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
    lines: Memo<Vec<DiffLine>>,
    added: Memo<usize>,
    removed: Memo<usize>,
}

/// Paired row for side-by-side split diff rendering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitDiffRow {
    /// Left (original) side line, if present.
    pub left: Option<DiffLine>,
    /// Right (modified) side line, if present.
    pub right: Option<DiffLine>,
}

const SR_ONLY_STYLE: &str = "position:absolute;width:1px;height:1px;padding:0;margin:-1px;\
    overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0;";

/// Pairs unified [`DiffLine`] entries into side-by-side [`SplitDiffRow`] rows.
pub fn pair_split_rows(lines: &[DiffLine]) -> Vec<SplitDiffRow> {
    let mut rows = Vec::with_capacity(lines.len());
    let mut i = 0usize;
    while let Some(line) = lines.get(i) {
        match line.kind {
            DiffLineKind::Context => {
                rows.push(SplitDiffRow { left: Some(line.clone()), right: Some(line.clone()) });
                i += 1;
            }
            DiffLineKind::Removed => {
                let mut removed = Vec::new();
                while let Some(cur) = lines.get(i)
                    && cur.kind == DiffLineKind::Removed
                {
                    removed.push(cur.clone());
                    i += 1;
                }
                let mut added = Vec::new();
                while let Some(cur) = lines.get(i)
                    && cur.kind == DiffLineKind::Added
                {
                    added.push(cur.clone());
                    i += 1;
                }
                let count = removed.len().max(added.len());
                for k in 0..count {
                    rows.push(SplitDiffRow {
                        left: removed.get(k).cloned(),
                        right: added.get(k).cloned(),
                    });
                }
            }
            DiffLineKind::Added => {
                rows.push(SplitDiffRow { left: None, right: Some(line.clone()) });
                i += 1;
            }
        }
    }
    rows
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
    let lines = use_memo(move || compute_line_diff(&original_sig.read(), &modified_sig.read()));
    let added =
        use_memo(move || lines.read().iter().filter(|l| l.kind == DiffLineKind::Added).count());
    let removed =
        use_memo(move || lines.read().iter().filter(|l| l.kind == DiffLineKind::Removed).count());
    use_context_provider(|| DiffCtx { mode, set_mode, lines, added, removed });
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
    let added = (ctx.added)();
    let removed = (ctx.removed)();
    rsx! {
        span {
            role: "group",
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
    /// Optional precomputed diff lines; when empty, automatically reads lines computed by [`Root`].
    #[props(default)]
    pub lines: Vec<DiffLine>,
    /// Additional HTML attributes.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
}

fn render_diff_line_content(line: &DiffLine) -> Element {
    rsx! {
        span { aria_hidden: "true", "{line.kind.prefix()}" }
        if let Some(prefix) = line.kind.aria_prefix() {
            span { style: SR_ONLY_STYLE, "{prefix}: " }
        }
        code { "{line.text}" }
    }
}

/// Accessible diff output body rendering unified or side-by-side split lines.
#[component]
pub fn Body(props: BodyProps) -> Element {
    let ctx = try_use_context::<DiffCtx>();
    let mode = ctx.map_or(DiffMode::Unified, |c| (c.mode)());
    let lines_prop = props.lines;
    let mut explicit_lines = use_signal(|| lines_prop.clone());
    use_effect(use_reactive!(|(lines_prop,)| {
        if *explicit_lines.peek() != lines_prop {
            explicit_lines.set(lines_prop);
        }
    }));
    let split_rows = use_memo(move || {
        if ctx.map_or(DiffMode::Unified, |c| (c.mode)()) != DiffMode::Split {
            return Vec::new();
        }
        let explicit = explicit_lines.read();
        if explicit.is_empty() {
            ctx.map_or_else(Vec::new, |c| pair_split_rows(&c.lines.read()))
        } else {
            pair_split_rows(&explicit)
        }
    });
    if mode == DiffMode::Split {
        let rows = split_rows.read();
        return rsx! {
            div {
                role: "region",
                aria_label: "Split diff lines",
                "data-slot": "diff-body",
                "data-mode": "split",
                ..props.attributes,
                for (idx, row) in rows.iter().enumerate() {
                    div {
                        key: "{idx}",
                        "data-slot": "diff-split-row",
                        div {
                            "data-slot": "diff-split-left",
                            "data-kind": row.left.as_ref().map_or("empty", |l| l.kind.as_str()),
                            if let Some(left) = &row.left {
                                {render_diff_line_content(left)}
                            }
                        }
                        div {
                            "data-slot": "diff-split-right",
                            "data-kind": row.right.as_ref().map_or("empty", |l| l.kind.as_str()),
                            if let Some(right) = &row.right {
                                {render_diff_line_content(right)}
                            }
                        }
                    }
                }
            }
        };
    }
    let resolved_lines = {
        let explicit = explicit_lines.read();
        if explicit.is_empty() {
            ctx.map_or_else(Vec::new, |c| c.lines.read().clone())
        } else {
            explicit.clone()
        }
    };
    rsx! {
        div {
            role: "region",
            aria_label: "Diff lines",
            "data-slot": "diff-body",
            "data-mode": "unified",
            ..props.attributes,
            for (idx, line) in resolved_lines.iter().enumerate() {
                div {
                    key: "{idx}",
                    "data-slot": "diff-line",
                    "data-kind": line.kind.as_str(),
                    {render_diff_line_content(line)}
                }
            }
        }
    }
}
