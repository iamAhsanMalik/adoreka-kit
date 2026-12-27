//! Bounded line-diff algorithm with prefix/suffix trimming and flat 1D DP storage.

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

/// Maximum LCS DP matrix cell count before falling back to linear emit (~4 MB with `u32`).
const MAX_LCS_CELLS: usize = 1_000_000;

fn push_lines(out: &mut Vec<DiffLine>, lines: &[&str], kind: DiffLineKind, start_line: usize) {
    for (idx, line) in lines.iter().enumerate() {
        let num = Some(start_line + idx + 1);
        out.push(DiffLine {
            kind,
            old_line: if kind == DiffLineKind::Added { None } else { num },
            new_line: if kind == DiffLineKind::Removed { None } else { num },
            text: (*line).to_string(),
        });
    }
}

/// Computes a deterministic line-by-line LCS diff between `original` and `modified`.
///
/// Trims identical prefix and suffix lines first, uses a flat 1D `u32` DP matrix for the
/// differing middle region, and falls back to linear remove/add output when the middle
/// region exceeds `1_000_000` cells (`MAX_LCS_CELLS`).
pub fn compute_line_diff(original: &str, modified: &str) -> Vec<DiffLine> {
    let a: Vec<&str> = original.lines().collect();
    let b: Vec<&str> = modified.lines().collect();
    let mut prefix = 0usize;
    while prefix < a.len() && prefix < b.len() && a.get(prefix) == b.get(prefix) {
        prefix += 1;
    }
    let mut suffix = 0usize;
    while suffix < a.len() - prefix
        && suffix < b.len() - prefix
        && a.get(a.len() - 1 - suffix) == b.get(b.len() - 1 - suffix)
    {
        suffix += 1;
    }
    let a_mid = a.get(prefix..a.len() - suffix).unwrap_or(&[]);
    let b_mid = b.get(prefix..b.len() - suffix).unwrap_or(&[]);
    let mut out = Vec::with_capacity(a.len() + b.len() - prefix - suffix);
    if let Some(pre) = a.get(..prefix) {
        push_lines(&mut out, pre, DiffLineKind::Context, 0);
    }
    if !a_mid.is_empty()
        && !b_mid.is_empty()
        && a_mid.len().saturating_mul(b_mid.len()) <= MAX_LCS_CELLS
    {
        diff_middle_lcs(a_mid, b_mid, prefix, &mut out);
    } else {
        push_lines(&mut out, a_mid, DiffLineKind::Removed, prefix);
        push_lines(&mut out, b_mid, DiffLineKind::Added, prefix);
    }
    let (a_suf, b_suf) = (a.len() - suffix, b.len() - suffix);
    for offset in 0..suffix {
        if let Some(line) = a.get(a_suf + offset) {
            out.push(DiffLine {
                kind: DiffLineKind::Context,
                old_line: Some(a_suf + offset + 1),
                new_line: Some(b_suf + offset + 1),
                text: (*line).to_string(),
            });
        }
    }
    out
}

fn diff_middle_lcs(a: &[&str], b: &[&str], offset: usize, out: &mut Vec<DiffLine>) {
    let (n, m, cols) = (a.len(), b.len(), b.len() + 1);
    let mut dp = vec![0u32; (n + 1) * cols];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let val = if a.get(i) == b.get(j) {
                dp.get((i + 1) * cols + j + 1).copied().unwrap_or(0).saturating_add(1)
            } else {
                dp.get((i + 1) * cols + j)
                    .copied()
                    .unwrap_or(0)
                    .max(dp.get(i * cols + j + 1).copied().unwrap_or(0))
            };
            if let Some(slot) = dp.get_mut(i * cols + j) {
                *slot = val;
            }
        }
    }
    let (mut i, mut j) = (0usize, 0usize);
    while i < n && j < m {
        if a.get(i) == b.get(j) {
            if let Some(line) = a.get(i) {
                out.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(offset + i + 1),
                    new_line: Some(offset + j + 1),
                    text: (*line).to_string(),
                });
            }
            i += 1;
            j += 1;
        } else if dp.get((i + 1) * cols + j) >= dp.get(i * cols + j + 1) {
            if let Some(line) = a.get(i) {
                out.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(offset + i + 1),
                    new_line: None,
                    text: (*line).to_string(),
                });
            }
            i += 1;
        } else {
            if let Some(line) = b.get(j) {
                out.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(offset + j + 1),
                    text: (*line).to_string(),
                });
            }
            j += 1;
        }
    }
    push_lines(out, a.get(i..).unwrap_or(&[]), DiffLineKind::Removed, offset + i);
    push_lines(out, b.get(j..).unwrap_or(&[]), DiffLineKind::Added, offset + j);
}
