//! Regression tests for PR 8 Wave 3 interactive widgets (diff, questionnaire, settings, grid, scroller).

use adoreka_headless::primitives::{
    diff::{self, DiffMode, compute_line_diff, pair_split_rows},
    grid_layout::{self, GridItemRect},
    message_scroller, questionnaire, settings,
};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn diff_body_inherits_root_lines_and_renders_split_mode() {
    let lines = compute_line_diff("alpha\nbeta", "alpha\ngamma");
    let rows = pair_split_rows(&lines);
    assert_eq!(rows.len(), 2);
    assert!(rows[1].left.is_some());
    assert!(rows[1].right.is_some());

    #[component]
    fn DiffApp() -> Element {
        rsx! {
            diff::Root {
                original: "old line\nkeep".to_string(),
                modified: "new line\nkeep".to_string(),
                default_mode: DiffMode::Split,
                diff::Header { diff::Stats {} diff::ModeToggle {} }
                diff::Body {}
            }
        }
    }

    let html = render(DiffApp);
    assert!(html.contains("data-mode=\"split\""));
    assert!(html.contains("data-slot=\"diff-split-row\""));
    assert!(html.contains("old line"));
    assert!(html.contains("new line"));
    assert!(html.contains("+1 -1"));
}

#[test]
fn questionnaire_settings_grid_and_scroller_wire_interactive_state() {
    #[component]
    fn InteractiveApp() -> Element {
        rsx! {
            questionnaire::Root { total_steps: 2,
                questionnaire::Progress {}
                questionnaire::Step { index: 0,
                    questionnaire::Question { default_value: vec!["ui".to_string()],
                        questionnaire::Option { value: "ui".to_string(), "UI" }
                    }
                }
                questionnaire::Navigation {
                    questionnaire::Prev { "Back" }
                    questionnaire::Next { "Next" }
                    questionnaire::Submit { "Done" }
                }
            }
            settings::Root { default_section: "general".to_string(),
                settings::Search {}
                settings::Sidebar {
                    settings::NavItem { section_id: "general".to_string(), "General" }
                    settings::NavItem { section_id: "billing".to_string(), "Billing" }
                }
                settings::Content {
                    settings::Section { id: "general".to_string(),
                        settings::Item { keywords: Some("theme dark".to_string()), "Theme" }
                    }
                    settings::Section { id: "billing".to_string(), "Billing panel" }
                }
            }
            grid_layout::Root { columns: 12, style: "gap: 8px;",
                grid_layout::Item { rect: GridItemRect::new(0, 0, 6, 2), style: "padding: 4px;",
                    grid_layout::Handle { "Move" }
                    grid_layout::ResizeHandle { "Resize" }
                }
            }
            message_scroller::Root { default_at_bottom: false,
                message_scroller::Viewport {
                    message_scroller::List { div { "Hello" } }
                }
                message_scroller::JumpToBottom { "Latest" }
            }
        }
    }

    let html = render(InteractiveApp);
    assert!(html.contains("aria-checked=\"true\""));
    assert!(html.contains("data-active-section=\"general\""));
    assert!(html.contains("id=\"billing\""));
    assert!(html.contains("data-hidden"));
    assert!(html.contains("aria-roledescription=\"move handle\""));
    assert!(html.contains("aria-roledescription=\"resize handle\""));
    assert!(html.contains("gap: 8px;"));
    assert!(html.contains("padding: 4px;"));
    assert!(html.contains("data-at-bottom=\"false\""));
    assert!(html.contains("data-visible=\"true\""));
}
