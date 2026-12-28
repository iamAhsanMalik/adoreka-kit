//! Attribute merging, boolean `data-*` flags, and overlay placement enums.

use dioxus::prelude::Attribute;
use dioxus_vdom::AttributeValue::Text;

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

/// Returns the last text value assigned to the `"id"` attribute in `attrs`, if any.
// Shared helper used by peer Wave 1 primitives for custom ID attribute extraction.
#[allow(dead_code)]
pub(crate) fn extract_id_attr(attrs: &[Attribute]) -> Option<String> {
    attrs.iter().rev().find_map(|a| match &a.value {
        Text(s) if a.name == "id" => Some(s.clone()),
        _ => None,
    })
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
