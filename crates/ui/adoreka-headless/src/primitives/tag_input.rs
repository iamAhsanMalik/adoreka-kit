//! Headless tag-input primitive with keyboard add/remove and duplicate gating.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::data_flag;

/// Validates and trims a candidate tag against `max_tags` and `allow_duplicates`.
#[must_use]
pub fn can_add_tag(
    tags: &[String],
    candidate: &str,
    max_tags: Option<usize>,
    allow_duplicates: bool,
) -> Option<String> {
    let trimmed = candidate.trim().trim_end_matches(',').trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(limit) = max_tags
        && tags.len() >= limit
    {
        return None;
    }
    if !allow_duplicates && tags.iter().any(|existing| existing.eq_ignore_ascii_case(trimmed)) {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Interactive chip/tag input supporting Enter, comma, and Backspace removal.
#[component]
pub fn TagInput(
    /// Current list of tags.
    tags: Vec<String>,
    /// Placeholder text shown in the entry input.
    #[props(default = "Add tag...".to_owned())]
    placeholder: String,
    /// Disables adding and removing tags when `true`.
    #[props(default = false)]
    disabled: bool,
    /// Optional upper bound on total tags.
    #[props(default)]
    max_tags: Option<usize>,
    /// Permits case-insensitive duplicate entries when `true`.
    #[props(default = false)]
    allow_duplicates: bool,
    /// Invoked with a validated, trimmed tag value to append.
    #[props(default)]
    on_add: Option<EventHandler<String>>,
    /// Invoked with the zero-based index of a tag to remove.
    #[props(default)]
    on_remove: Option<EventHandler<usize>>,
    /// Additional attributes forwarded to the outer container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let mut draft = use_signal(String::new);
    let at_limit = max_tags.is_some_and(|limit| tags.len() >= limit);
    let tags_for_enter = tags.clone();
    let tag_count = tags.len();

    rsx! {
        div {
            "data-slot": "tag-input",
            "data-disabled": data_flag(disabled),
            "data-limit-reached": data_flag(at_limit),
            ..attributes,
            ul {
                "data-slot": "tag-input-list",
                for (idx, tag) in tags.into_iter().enumerate() {
                    {
                        let remove_label = format!("Remove tag {tag}");
                        rsx! {
                            li {
                                key: "{idx}-{tag}",
                                "data-slot": "tag-input-item",
                                span { "data-slot": "tag-input-label", {tag} }
                                button {
                                    r#type: "button",
                                    disabled,
                                    "data-slot": "tag-input-remove",
                                    "aria-label": remove_label,
                                    onclick: move |_| {
                                        if !disabled && let Some(handler) = on_remove {
                                            handler.call(idx);
                                        }
                                    },
                                    "×"
                                }
                            }
                        }
                    }
                }
            }
            input {
                r#type: "text",
                value: draft(),
                placeholder,
                disabled: disabled || at_limit,
                "aria-label": "Add tag",
                "data-slot": "tag-input-control",
                oninput: move |evt| draft.set(evt.value()),
                onkeydown: move |evt| {
                    if disabled {
                        return;
                    }
                    let key = evt.key();
                    let is_commit = key == Key::Named(NamedKey::Enter)
                        || matches!(&key, Key::Character(ch) if ch == ",");
                    if is_commit {
                        evt.prevent_default();
                        if let Some(clean) =
                            can_add_tag(&tags_for_enter, &draft(), max_tags, allow_duplicates)
                        {
                            draft.set(String::new());
                            if let Some(handler) = on_add {
                                handler.call(clean);
                            }
                        }
                    } else if key == Key::Named(NamedKey::Backspace)
                        && draft().is_empty()
                        && tag_count > 0
                        && let Some(handler) = on_remove
                    {
                        handler.call(tag_count - 1);
                    }
                },
            }
        }
    }
}
