//! Regression and accessibility tests for PR #61B custom overlays and enterprise primitives.

use std::cell::RefCell;
use std::rc::Rc;

use adoreka_headless::primitives::language_switcher::{LanguageOption, LanguageSwitcher};
use adoreka_headless::primitives::notifications::{NotificationItem, NotificationPopover};
use adoreka_headless::primitives::questionnaire::{self, use_questionnaire};
use adoreka_headless::primitives::settings;
use adoreka_headless::primitives::sidebar_frame::{
    SidebarFrame, SidebarNavItem, SidebarNavSection, SidebarProvider,
};
use adoreka_headless::primitives::split_button::{SplitButton, SplitButtonItem};
use adoreka_headless::primitives::switcher::{ScopeOption, ScopeSwitcher, filter_scopes};
use adoreka_headless::primitives::user_menu::{UserMenu, UserMenuItem, UserProfileInfo};
use adoreka_headless::primitives::{app_shell, topbar_frame};
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;

fn render_ticks(dom: &mut VirtualDom, ticks: usize) -> String {
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(dom)
}

fn render_with_effects(f: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(f);
    dom.rebuild_in_place();
    render_ticks(&mut dom, 3)
}

#[test]
fn language_switcher_guards_aria_controls_roving_and_merges_id() {
    let closed_html = render_with_effects(|| {
        rsx! {
            LanguageSwitcher {
                id: "lang-root",
                value: "en".to_owned(),
                options: vec![
                    LanguageOption::new("en", "English", "English"),
                    LanguageOption::new("ur", "Urdu", "اردو").rtl(true),
                ],
            }
        }
    });
    assert!(closed_html.contains(r#"id="lang-root""#), "{closed_html}");
    assert!(closed_html.contains(r#"id="lang-root-trigger""#), "{closed_html}");
    assert!(!closed_html.contains("aria-controls="), "closed trigger must omit aria-controls");

    let open_html = render_with_effects(|| {
        rsx! {
            LanguageSwitcher {
                id: "lang-open",
                value: "en".to_owned(),
                default_open: true,
                options: vec![
                    LanguageOption::new("en", "English", "English"),
                    LanguageOption::new("fr", "French", "Français"),
                ],
            }
        }
    });
    assert!(open_html.contains("aria-controls=\""), "open trigger must emit aria-controls");
    assert!(open_html.contains(r#"tabindex="0""#), "first option should be tab stop");
    assert!(open_html.contains(r#"tabindex="-1""#), "subsequent options should be -1");
}

#[test]
fn scope_switcher_guards_aria_controls_and_uses_unicode_filter() {
    let opts = vec![
        ScopeOption::new("u", "Über Corp").domain("uber.example"),
        ScopeOption::new("c", "Café Studio").meta("Pro"),
    ];
    assert_eq!(filter_scopes(&opts, "übe").len(), 1);
    assert_eq!(filter_scopes(&opts, "café").len(), 1);

    let closed_html = render_with_effects(|| {
        rsx! {
            ScopeSwitcher {
                active_id: "u".to_owned(),
                options: vec![ScopeOption::new("u", "Über Corp")],
            }
        }
    });
    assert!(!closed_html.contains("aria-controls="), "closed scope trigger omits aria-controls");

    let open_html = render_with_effects(|| {
        rsx! {
            ScopeSwitcher {
                default_open: true,
                active_id: "u".to_owned(),
                options: vec![ScopeOption::new("u", "Über Corp"), ScopeOption::new("c", "Café")],
            }
        }
    });
    assert!(open_html.contains("aria-controls=\""), "open scope trigger emits aria-controls");
}

#[test]
fn user_menu_guards_aria_controls_when_closed() {
    let closed_html = render_with_effects(|| {
        rsx! {
            UserMenu {
                profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com"),
                items: vec![UserMenuItem::new("profile", "Profile")],
            }
        }
    });
    assert!(!closed_html.contains("aria-controls="), "closed user menu omits aria-controls");

    let open_html = render_with_effects(|| {
        rsx! {
            UserMenu {
                default_open: true,
                profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com"),
                items: vec![UserMenuItem::new("profile", "Profile")],
            }
        }
    });
    assert!(open_html.contains("aria-controls=\""), "open user menu emits aria-controls");
}

#[test]
fn split_button_adds_menu_aria_label_and_closes_when_disabled() {
    let html = render_with_effects(|| {
        rsx! {
            SplitButton {
                label: "Save".to_owned(),
                menu_aria_label: "Save actions".to_owned(),
                items: vec![SplitButtonItem::new("copy", "Save copy")],
            }
        }
    });
    assert!(html.contains(r#"aria-label="Save actions""#));
    assert!(!html.contains("aria-controls="));

    #[component]
    fn DisabledToggleApp() -> Element {
        let disabled = use_signal(|| true);
        rsx! {
            SplitButton {
                label: "Save".to_owned(),
                disabled: disabled(),
                menu_aria_label: "Save actions".to_owned(),
                items: vec![SplitButtonItem::new("copy", "Save copy")],
            }
        }
    }
    let disabled_html = render_with_effects(DisabledToggleApp);
    assert!(disabled_html.contains(r#"data-disabled="""#));
    assert!(!disabled_html.contains(r#"role="menu""#));
}

#[test]
fn notifications_wcag_label_in_name_and_controlled_open() {
    let zero_html = render_with_effects(|| {
        rsx! {
            NotificationPopover {
                items: vec![NotificationItem::new("n1", "Old", "1d").unread(false)],
            }
        }
    });
    assert!(zero_html.contains(r#"aria-label="Notifications""#), "{zero_html}");
    assert!(
        zero_html.contains(r#"aria-hidden="true""#),
        "zero badge must be hidden from accessible name: {zero_html}"
    );
    assert!(!zero_html.contains("aria-controls="), "closed popover omits aria-controls");

    let controlled_html = render_with_effects(|| {
        let open = use_signal(|| Some(true));
        rsx! {
            NotificationPopover {
                open,
                items: vec![NotificationItem::new("n2", "New", "1m").unread(true)],
            }
        }
    });
    assert!(controlled_html.contains(r#"role="dialog""#), "controlled open=true renders dialog");
    assert!(controlled_html.contains("aria-controls=\""), "open popover emits aria-controls");
    assert!(controlled_html.contains(r#"aria-label="1 unread notifications""#));
}

#[test]
fn app_shell_omits_dangling_controls_and_forced_ltr_dir() {
    let no_sidebar_html = render_with_effects(|| {
        rsx! {
            app_shell::AppShell {
                topbar: rsx! {
                    topbar_frame::TopbarFrame {
                        show_mobile_menu_button: true,
                        on_toggle_sidebar: move |()| {},
                    }
                },
                "Body"
            }
        }
    });
    assert!(!no_sidebar_html.contains("dir=\"ltr\""), "must not force dir=ltr: {no_sidebar_html}");
    assert!(
        !no_sidebar_html.contains("aria-controls="),
        "topbar must not emit dangling aria-controls without sidebar: {no_sidebar_html}"
    );
    assert!(no_sidebar_html.contains(r#"aria-label="Toggle sidebar""#));
    assert!(no_sidebar_html.contains("Sidebar"));

    let rtl_modal_html = render_with_effects(|| {
        rsx! {
            app_shell::AppShell {
                rtl: true,
                mobile_menu_open: true,
                sidebar: rsx! { nav { "Nav" } },
                topbar: rsx! {
                    topbar_frame::TopbarFrame { show_mobile_menu_button: true }
                },
                "Body"
            }
        }
    });
    assert!(rtl_modal_html.contains(r#"dir="rtl""#));
    assert!(rtl_modal_html.contains(r#"tabindex="-1""#), "modal aside needs tabindex=-1");
    assert!(rtl_modal_html.contains("aria-controls=\""), "sidebar present emits aria-controls");
}

#[test]
fn sidebar_frame_connects_provider_sanitizes_id_and_opts_out_shortcut() {
    let html = render_with_effects(|| {
        let sections = vec![
            SidebarNavSection::new(
                "team settings",
                vec![SidebarNavItem::new("members", "Members").active(true)],
            )
            .label("Team Settings"),
        ];
        rsx! {
            SidebarProvider {
                default_collapsed: true,
                enable_shortcut: false,
                SidebarFrame { sections }
            }
        }
    });
    assert!(html.contains(r#"data-slot="sidebar-frame""#));
    let nav_tag = html
        .split_once(r#"<nav data-slot="sidebar-frame""#)
        .and_then(|(_, rest)| rest.split_once('>').map(|(tag, _)| tag))
        .unwrap_or("");
    assert!(
        nav_tag.contains(r#"data-collapsed="""#),
        "SidebarFrame should reflect SidebarProvider collapsed state: {html}"
    );
    assert!(html.contains("-sec-team-settings\""), "whitespace in section.id must be sanitized");
    assert!(!html.contains("-sec-team settings"), "raw whitespace must not appear in DOM id");
}

#[test]
fn settings_uses_data_flag_no_aria_pressed_and_unicode_search() {
    let html = render_with_effects(|| {
        rsx! {
            settings::Root {
                default_section: "display".to_owned(),
                settings::Search {}
                settings::Sidebar {
                    settings::NavItem { section_id: "display".to_owned(), "Display" }
                    settings::NavItem { section_id: "audio".to_owned(), "Audio" }
                }
                settings::Content {
                    settings::Section {
                        id: "display".to_owned(),
                        keywords: Some("Größe Übersicht".to_owned()),
                        "Display panel"
                    }
                    settings::Section { id: "audio".to_owned(), "Audio panel" }
                }
            }
        }
    });
    assert!(!html.contains(r#"data-searching="false""#), "data-searching must use data_flag");
    assert!(!html.contains("aria-pressed="), "NavItem must not conflict aria-current/aria-pressed");
    assert!(html.contains(r#"aria-current="page""#));
}

#[test]
fn questionnaire_preserves_unnamed_answers_across_steps_and_labels_radiogroup() {
    #[derive(Clone)]
    struct HandleSlot(Rc<RefCell<Option<questionnaire::QuestionnaireHandle>>>);
    impl PartialEq for HandleSlot {
        fn eq(&self, other: &Self) -> bool {
            Rc::ptr_eq(&self.0, &other.0)
        }
    }

    let handle_slot = HandleSlot(Rc::new(RefCell::new(None)));
    let capture = handle_slot.clone();

    #[component]
    fn Probe(slot: HandleSlot) -> Element {
        let handle = use_questionnaire();
        *slot.0.borrow_mut() = handle;
        rsx! {}
    }

    let mut dom = VirtualDom::new_with_props(
        |slot: HandleSlot| {
            rsx! {
                questionnaire::Root {
                    total_steps: 2,
                    Probe { slot }
                    questionnaire::Header {
                        questionnaire::Title { id: "survey-heading", "Customer Survey" }
                    }
                    questionnaire::Step {
                        index: 0,
                        questionnaire::Question {
                            questionnaire::Option { value: "yes".to_owned(), "Yes" }
                            questionnaire::Option { value: "no".to_owned(), "No" }
                        }
                    }
                    questionnaire::Step {
                        index: 1,
                        questionnaire::Question {
                            questionnaire::Option { value: "done".to_owned(), "Done" }
                        }
                    }
                }
            }
        },
        capture,
    );
    dom.rebuild_in_place();
    let step0_html = render_ticks(&mut dom, 3);
    assert!(
        step0_html.contains(r#"aria-labelledby="survey-heading""#),
        "radiogroup must reference Title id: {step0_html}"
    );

    let handle = handle_slot.0.borrow().expect("questionnaire handle captured");
    handle.set_answer("step-0-q-0", vec!["no".to_owned()]);
    handle.set_step(1);
    let _ = render_ticks(&mut dom, 3);
    handle.set_step(0);
    let back_html = render_ticks(&mut dom, 3);
    assert_eq!(handle.answer("step-0-q-0"), Some(vec!["no".to_owned()]));
    assert!(
        back_html.contains(r#"aria-checked="true""#),
        "unnamed question must restore persisted answer after Prev/Next: {back_html}"
    );
}
