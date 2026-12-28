//! Typeahead matching and timer reset helpers for `select` primitives.

use dioxus::prelude::*;

use super::context::SelectBaseCtx;
use crate::core::dom;

/// Clears the buffered typeahead string and cancels any pending 500ms reset timer.
pub(super) fn reset_typeahead(mut base: SelectBaseCtx) {
    if let Ok(mut buf) = base.typeahead.try_write()
        && !buf.is_empty()
    {
        buf.clear();
    }
    if let Ok(mut timer) = base.typeahead_timer.try_write() {
        *timer = None;
    }
}

/// Processes a typed character for select typeahead (ignores leading Space, cycles same-letter).
pub(super) fn handle_typeahead_char(mut base: SelectBaseCtx, ch: &str) {
    if ch == " " && base.typeahead.peek().is_empty() {
        return;
    }
    let ch_lower = ch.to_lowercase();
    let prev = base.typeahead.peek().clone();
    let cur_idx = *base.roving.focused_index.peek();
    let mut typeahead_sig = base.typeahead;
    let guard = dom::schedule_timeout(500, move || {
        if let Ok(mut buf) = typeahead_sig.try_write() {
            buf.clear();
        }
    });
    if let Ok(mut timer) = base.typeahead_timer.try_write() {
        *timer = guard;
    }
    let labels = base.item_labels.peek();
    if let Some((target, next_buf)) = next_typeahead_match(&labels, &prev, &ch_lower, cur_idx) {
        *base.typeahead.write() = next_buf;
        base.roving.focus_index(target);
    } else {
        base.typeahead.write().clear();
    }
}

pub(super) fn next_typeahead_match(
    labels: &[(usize, String, bool)],
    prev: &str,
    ch_lower: &str,
    current_idx: usize,
) -> Option<(usize, String)> {
    let prefix = format!("{prev}{ch_lower}");
    let repeated_single = !prev.is_empty()
        && !ch_lower.is_empty()
        && ch_lower.chars().count() == 1
        && prefix.chars().all(|c| ch_lower.starts_with(c));
    if repeated_single {
        if let Some(target) = find_enabled_match_after(labels, ch_lower, current_idx) {
            return Some((target, ch_lower.to_owned()));
        }
    } else if let Some(target) = find_enabled_match(labels, &prefix) {
        return Some((target, prefix));
    }
    find_enabled_match_after(labels, ch_lower, current_idx).map(|t| (t, ch_lower.to_owned()))
}

fn find_enabled_match(labels: &[(usize, String, bool)], prefix: &str) -> Option<usize> {
    labels
        .iter()
        .filter(|(_, lbl, disabled)| !*disabled && lbl.starts_with(prefix))
        .min_by_key(|(idx, _, _)| *idx)
        .map(|(idx, _, _)| *idx)
}

fn find_enabled_match_after(
    labels: &[(usize, String, bool)],
    prefix: &str,
    current_idx: usize,
) -> Option<usize> {
    let mut matches: Vec<usize> = labels
        .iter()
        .filter(|(_, lbl, disabled)| !*disabled && lbl.starts_with(prefix))
        .map(|(idx, _, _)| *idx)
        .collect();
    matches.sort_unstable();
    matches.iter().copied().find(|&i| i > current_idx).or_else(|| matches.first().copied())
}

#[cfg(test)]
mod tests {
    use super::next_typeahead_match;

    #[test]
    fn repeated_letter_cycles_enabled_matches_and_wraps() {
        let labels = vec![
            (0, "apple".to_string(), false),
            (1, "apricot".to_string(), true),
            (2, "avocado".to_string(), false),
            (3, "banana".to_string(), false),
        ];
        let first = next_typeahead_match(&labels, "", "a", 3);
        assert_eq!(first, Some((0, "a".to_string())));
        let second = next_typeahead_match(&labels, "a", "a", 0);
        assert_eq!(second, Some((2, "a".to_string())));
        let wrapped = next_typeahead_match(&labels, "a", "a", 2);
        assert_eq!(wrapped, Some((0, "a".to_string())));
        let multi = next_typeahead_match(&labels, "a", "v", 0);
        assert_eq!(multi, Some((2, "av".to_string())));
    }
}
