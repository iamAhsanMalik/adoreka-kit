//! Regression tests for PR #42: dynamic `ChoiceCards` roving hooks, bounded LCS diff, and overlays.

use adoreka_headless::diff::{DiffLineKind, compute_line_diff};
use adoreka_headless::{
    ChoiceCardOption, CommandItem, LightboxItem, choice_cards, command_palette, confirm_dialog,
    media_lightbox,
};
use dioxus::prelude::*;

#[test]
fn choice_cards_handles_dynamic_option_counts() {
    #[component]
    fn Demo(count: usize) -> Element {
        let options: Vec<ChoiceCardOption> = (0..count)
            .map(|i| ChoiceCardOption::new(format!("opt-{i}"), format!("Option {i}")))
            .collect();
        rsx! {
            choice_cards::ChoiceCards {
                options,
                value: "opt-0".to_owned(),
            }
        }
    }

    for count in [2usize, 4, 1, 0, 5] {
        let html = dioxus_ssr::render_element(rsx! { Demo { count } });
        assert!(html.contains("data-slot=\"choice-cards\""));
        assert_eq!(html.matches("data-slot=\"choice-card\"").count(), count);
    }
}

#[test]
fn compute_line_diff_handles_identical_prefix_suffix_and_changes() {
    let same = "a\nb\nc";
    let res = compute_line_diff(same, same);
    assert_eq!(res.len(), 3);
    assert!(res.iter().all(|l| l.kind == DiffLineKind::Context));

    let a = "head\nold1\nkeep\nold2\ntail";
    let b = "head\nnew1\nkeep\nnew2\ntail";
    let res = compute_line_diff(a, b);
    assert_eq!(
        res.first().map(|l| (l.kind, l.old_line, l.new_line)),
        Some((DiffLineKind::Context, Some(1), Some(1)))
    );
    assert_eq!(
        res.last().map(|l| (l.kind, l.old_line, l.new_line)),
        Some((DiffLineKind::Context, Some(5), Some(5)))
    );
    assert_eq!(res.iter().filter(|l| l.kind == DiffLineKind::Removed).count(), 2);
    assert_eq!(res.iter().filter(|l| l.kind == DiffLineKind::Added).count(), 2);
    assert_eq!(res.iter().filter(|l| l.kind == DiffLineKind::Context).count(), 3);
}

#[test]
fn compute_line_diff_falls_back_cleanly_on_large_inputs() {
    use std::fmt::Write;
    let mut orig = String::new();
    let mut modi = String::new();
    for i in 0..2_000 {
        let _ = writeln!(orig, "old line {i}");
        let _ = writeln!(modi, "new line {i}");
    }
    let res = compute_line_diff(&orig, &modi);
    assert_eq!(res.len(), 4_000);
    assert_eq!(res.iter().filter(|l| l.kind == DiffLineKind::Removed).count(), 2_000);
    assert_eq!(res.iter().filter(|l| l.kind == DiffLineKind::Added).count(), 2_000);
    assert_eq!(res.first().and_then(|l| l.old_line), Some(1));
    assert_eq!(res.last().and_then(|l| l.new_line), Some(2_000));
}

#[test]
fn overlays_render_without_render_time_signal_writes() {
    #[component]
    fn Demo() -> Element {
        rsx! {
            command_palette::CommandPaletteFrame {
                open: true,
                items: vec![CommandItem::new("open", "Open file", "General")],
            }
            confirm_dialog::ConfirmDialog {
                open: true,
                title: "Delete project".to_owned(),
            }
            media_lightbox::MediaLightbox {
                open: true,
                items: vec![LightboxItem::image("a.png")],
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { Demo {} });
    assert!(html.contains("data-slot=\"command-palette-portal\""));
    assert!(html.contains("data-slot=\"confirm-dialog-portal\""));
    assert!(html.contains("data-slot=\"media-lightbox-portal\""));
}
