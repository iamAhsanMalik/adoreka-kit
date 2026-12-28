//! Dock orientation and serializable layout state helpers.

/// Split orientation for dock containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockOrientation {
    /// Horizontal pane split.
    #[default]
    Horizontal,
    /// Vertical pane split.
    Vertical,
}

impl DockOrientation {
    /// Returns the `data-orientation` token.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Serializable snapshot of active dock pane ratios and active tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockLayoutState {
    /// Primary split ratio percentage (`10..=90`).
    pub split_pct: u8,
    /// Currently zoomed pane identifier, if any.
    pub zoomed_pane: Option<String>,
    /// Currently active tab identifier, if any.
    pub active_tab: Option<String>,
}

impl Default for DockLayoutState {
    fn default() -> Self {
        Self { split_pct: 50, zoomed_pane: None, active_tab: None }
    }
}

/// Encodes [`DockLayoutState`] into a compact pipe-delimited string with `\` and `|` escaped.
pub fn encode_layout(state: &DockLayoutState) -> String {
    let zoom = escape_field(state.zoomed_pane.as_deref().unwrap_or(""));
    let tab = escape_field(state.active_tab.as_deref().unwrap_or(""));
    format!("v1|{}|{zoom}|{tab}", state.split_pct.clamp(10, 90))
}

/// Decodes a string emitted by [`encode_layout`], falling back to defaults on invalid input.
pub fn decode_layout(raw: &str) -> DockLayoutState {
    let parts = split_escaped(raw);
    if parts.first().map(String::as_str) != Some("v1") {
        return DockLayoutState::default();
    }
    DockLayoutState {
        split_pct: parts.get(1).and_then(|s| s.parse::<u8>().ok()).unwrap_or(50).clamp(10, 90),
        zoomed_pane: parts.get(2).filter(|s| !s.is_empty()).cloned(),
        active_tab: parts.get(3).filter(|s| !s.is_empty()).cloned(),
    }
}

fn escape_field(raw: &str) -> String {
    raw.chars().fold(String::with_capacity(raw.len()), |mut out, ch| {
        if matches!(ch, '\\' | '|') {
            out.push('\\');
        }
        out.push(ch);
        out
    })
}

fn split_escaped(raw: &str) -> Vec<String> {
    let (mut parts, mut cur, mut esc) = (Vec::new(), String::new(), false);
    for ch in raw.chars() {
        match (esc, ch) {
            (true, c) => {
                cur.push(c);
                esc = false;
            }
            (false, '\\') => esc = true,
            (false, '|') => parts.push(std::mem::take(&mut cur)),
            (false, c) => cur.push(c),
        }
    }
    if esc {
        cur.push('\\');
    }
    parts.push(cur);
    parts
}
