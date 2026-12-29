//! Attribute merging, boolean `data-*` flags, and overlay placement enums.

use dioxus::prelude::*;
use dioxus_vdom::AttributeValue::Text;
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "enterprise",
))]
use dioxus_vdom::use_drop;

/// Converts a boolean state into a Base UI presence attribute (`""` when true, omitted when false).
#[inline]
pub const fn data_flag(active: bool) -> Option<&'static str> {
    if active { Some("") } else { None }
}

/// Converts a boolean state into an explicit WAI-ARIA string value (`"true"` or `"false"`).
#[inline]
pub const fn aria_bool(active: bool) -> &'static str {
    if active { "true" } else { "false" }
}

/// Side on which floating content appears relative to its trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentSide {
    /// Positioned above the trigger.
    Top,
    /// Positioned to the right of the trigger.
    Right,
    /// Positioned below the trigger.
    #[default]
    Bottom,
    /// Positioned to the left of the trigger.
    Left,
}

impl ContentSide {
    /// Returns the `data-side` attribute token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

/// Alignment of floating content along the trigger axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ContentAlign {
    /// Aligned to the start edge of the trigger.
    Start,
    /// Centered relative to the trigger.
    #[default]
    Center,
    /// Aligned to the end edge of the trigger.
    End,
}

impl ContentAlign {
    /// Returns the `data-align` attribute token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Merges multiple attribute vectors deterministically.
///
/// Later lists win for matching `(name, namespace)` pairs; `class` values are concatenated
/// with a single space, `style` values are concatenated with `; `, and volatility is preserved
/// if any source entry was volatile.
pub fn merge_attributes(mut lists: Vec<Vec<Attribute>>) -> Vec<Attribute> {
    let mut merged = Vec::new();
    for list in &mut lists {
        list.sort_by_key(|a| a.name);
    }
    let mut iters: Vec<_> = lists.into_iter().map(|l| l.into_iter().peekable()).collect();

    while let Some(min_name) = iters.iter_mut().filter_map(|it| it.peek().map(|a| a.name)).min() {
        let mut by_namespace: Vec<Attribute> = Vec::new();
        for iter in &mut iters {
            while let Some(attr) = iter.next_if(|a| a.name == min_name) {
                insert_or_merge_attr(&mut by_namespace, attr);
            }
        }
        merged.extend(by_namespace);
    }

    merged
}

fn insert_or_merge_attr(by_namespace: &mut Vec<Attribute>, attr: Attribute) {
    if let Some(existing) = by_namespace.iter_mut().find(|a| a.namespace == attr.namespace) {
        if attr.name == "class" || attr.name == "style" {
            let was_volatile = existing.volatile;
            match (&existing.value, &attr.value) {
                (Text(a), Text(b)) => {
                    *existing = Attribute {
                        name: attr.name,
                        namespace: attr.namespace,
                        volatile: was_volatile || attr.volatile,
                        value: Text(if attr.name == "class" {
                            join_class(a, b)
                        } else {
                            join_style(a, b)
                        }),
                    };
                }
                (Text(_), dioxus_vdom::AttributeValue::None) => {
                    existing.volatile |= attr.volatile;
                }
                _ => *existing = attr,
            }
        } else {
            *existing = attr;
        }
    } else {
        by_namespace.push(attr);
    }
}

/// Prepends an optional explicit `class` string to `attributes` using [`merge_attributes`].
#[cfg(any(feature = "core", feature = "forms"))]
pub(crate) fn merge_class_attributes(
    class: Option<String>,
    attributes: Vec<Attribute>,
) -> Vec<Attribute> {
    let mut base = Vec::new();
    if let Some(cls) = class {
        base.push(Attribute::new("class", cls, None, false));
    }
    merge_attributes(vec![base, attributes])
}

/// Returns the last non-empty text value assigned to the HTML `"id"` attribute in `attrs`.
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "enterprise",
))]
pub(crate) fn extract_id_attr(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().rev().find_map(|a| match &a.value {
        Text(s) if a.name == "id" && a.namespace.is_none() && !s.is_empty() => Some(s.clone()),
        _ => None,
    })
}

/// Synchronizes `id_sig` with an explicit `"id"` attribute in `attrs` and restores the
/// generated ID on unmount so peer ARIA references (`aria-controls`, `aria-labelledby`) stay valid.
#[cfg(any(
    feature = "core",
    feature = "forms",
    feature = "data",
    feature = "media",
    feature = "enterprise",
))]
pub(crate) fn use_sync_explicit_id(mut id_sig: Signal<String>, attrs: &[Attribute]) {
    let custom_id = extract_id_attr(attrs);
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

fn join_class(a: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    if !a.is_empty() && !b.is_empty() { format!("{a} {b}") } else { format!("{a}{b}") }
}

fn join_style(a: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    match (a.is_empty(), b.is_empty()) {
        (true, true) => String::new(),
        (false, true) => a.to_owned(),
        (true, false) => b.to_owned(),
        (false, false) => {
            if a.ends_with(';') {
                format!("{a} {b}")
            } else {
                format!("{a}; {b}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_style_handles_semicolons_and_empty_sides() {
        assert_eq!(join_style("color: red", "background: blue"), "color: red; background: blue");
        assert_eq!(join_style("color: red;", "background: blue"), "color: red; background: blue");
        assert_eq!(join_style("", "margin: 0"), "margin: 0");
        assert_eq!(join_style("margin: 0", "   "), "margin: 0");
    }

    #[test]
    fn extract_id_attr_returns_last_text_id() {
        let attrs = vec![
            Attribute::new("id", "first", None, false),
            Attribute::new("class", "btn", None, false),
            Attribute::new("id", "second", None, false),
            Attribute::new("id", dioxus_vdom::AttributeValue::None, None, false),
        ];
        assert_eq!(extract_id_attr(&attrs).as_deref(), Some("second"));
        assert_eq!(extract_id_attr(&[]), None);
    }
}
