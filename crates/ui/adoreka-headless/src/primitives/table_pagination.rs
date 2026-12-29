//! Headless table-pagination bar primitive with pure bounds calculation.

use dioxus::prelude::*;

/// Computes `(total_pages, start_item, end_item)` for one-based pagination display.
#[must_use]
pub fn pagination_bounds(
    page: usize,
    page_size: usize,
    total_items: usize,
) -> (usize, usize, usize) {
    if total_items == 0 || page_size == 0 {
        return (1, 0, 0);
    }
    let total_pages = total_items.div_ceil(page_size).max(1);
    let clamped_page = page.clamp(1, total_pages);
    let start =
        clamped_page.saturating_sub(1).saturating_mul(page_size).saturating_add(1).min(total_items);
    let end = start.saturating_add(page_size.saturating_sub(1)).min(total_items);
    (total_pages, start, end)
}

/// Accessible table pagination controls with page-size selector and range summary.
#[component]
pub fn TablePaginationBar(
    /// Current one-based page number.
    page: usize,
    /// Active number of rows per page.
    page_size: usize,
    /// Total count of matching items across all pages.
    total_items: usize,
    /// Available page-size selector choices.
    #[props(default = vec![8, 15, 25, 50])]
    page_size_options: Vec<usize>,
    /// Plural noun displayed in the item range summary.
    #[props(default = "items".to_owned())]
    item_label: String,
    /// Invoked with the requested one-based page number.
    #[props(default)]
    on_page_change: Option<EventHandler<usize>>,
    /// Invoked with the selected page size.
    #[props(default)]
    on_page_size_change: Option<EventHandler<usize>>,
    /// Additional attributes forwarded to the `<nav>` landmark.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let (total_pages, start, end) = pagination_bounds(page, page_size, total_items);
    let current = page.clamp(1, total_pages);
    let at_start = current <= 1;
    let at_end = current >= total_pages;
    let mut effective_options: Vec<usize> = Vec::with_capacity(page_size_options.len() + 1);
    for opt in page_size_options {
        if opt > 0 && !effective_options.contains(&opt) {
            effective_options.push(opt);
        }
    }
    if !effective_options.is_empty() && page_size > 0 && !effective_options.contains(&page_size) {
        effective_options.push(page_size);
        effective_options.sort_unstable();
    }

    rsx! {
        nav {
            "aria-label": "Pagination",
            "data-slot": "table-pagination-bar",
            ..attributes,
            span {
                "data-slot": "table-pagination-summary",
                aria_live: "polite",
                if total_items == 0 {
                    "0 {item_label}"
                } else if page_size == 0 {
                    "{total_items} {item_label}"
                } else {
                    "{start}–{end} of {total_items} {item_label}"
                }
            }
            if !effective_options.is_empty() {
                select {
                    "aria-label": "Rows per page",
                    "data-slot": "table-pagination-size",
                    value: (page_size > 0).then(|| page_size.to_string()),
                    onchange: move |evt| {
                        if let Ok(next_size) = evt.value().parse::<usize>()
                            && let Some(handler) = on_page_size_change
                        {
                            handler.call(next_size);
                        }
                    },
                    for option in effective_options {
                        option {
                            key: "{option}",
                            value: "{option}",
                            selected: option == page_size,
                            "{option}"
                        }
                    }
                }
            }
            {render_page_controls(current, total_pages, at_start, at_end, on_page_change)}
        }
    }
}

fn render_page_controls(
    current: usize,
    total_pages: usize,
    at_start: bool,
    at_end: bool,
    on_page_change: Option<EventHandler<usize>>,
) -> Element {
    rsx! {
        div { "data-slot": "table-pagination-controls",
            button {
                r#type: "button", disabled: at_start, "aria-label": "First page",
                "data-slot": "table-pagination-first",
                onclick: move |_| { if !at_start && let Some(h) = on_page_change { h.call(1); } }, "«"
            }
            button {
                r#type: "button", disabled: at_start, "aria-label": "Previous page",
                "data-slot": "table-pagination-prev",
                onclick: move |_| { if !at_start && let Some(h) = on_page_change { h.call(current.saturating_sub(1).max(1)); } }, "‹"
            }
            span { "data-slot": "table-pagination-status", "Page {current} of {total_pages}" }
            button {
                r#type: "button", disabled: at_end, "aria-label": "Next page",
                "data-slot": "table-pagination-next",
                onclick: move |_| { if !at_end && let Some(h) = on_page_change { h.call(current.saturating_add(1).min(total_pages)); } }, "›"
            }
            button {
                r#type: "button", disabled: at_end, "aria-label": "Last page",
                "data-slot": "table-pagination-last",
                onclick: move |_| { if !at_end && let Some(h) = on_page_change { h.call(total_pages); } }, "»"
            }
        }
    }
}
