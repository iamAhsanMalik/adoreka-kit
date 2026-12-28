//! Unit and SSR WAI-ARIA regression tests for Wave 4D workspace, chat, and menu primitives.

use std::cell::Cell;
use std::rc::Rc;

use adoreka_headless::prelude::*;
use dioxus::core::NoOpMutations;
use dioxus::prelude::*;
use dioxus_ssr::render_element;

fn render_after_ticks(mut dom: VirtualDom, ticks: usize) -> String {
    dom.rebuild_in_place();
    for _ in 0..ticks {
        dom.render_immediate(&mut NoOpMutations);
    }
    dioxus_ssr::render(&dom)
}

#[test]
fn dock_layout_escapes_delimiters_and_backslashes() {
    let state = DockLayoutState {
        split_pct: 42,
        zoomed_pane: Some("left|main\\1".to_owned()),
        active_tab: Some("tab|a\\".to_owned()),
    };
    let encoded = dock::encode_layout(&state);
    assert_eq!(encoded, r"v1|42|left\|main\\1|tab\|a\\");
    assert_eq!(dock::decode_layout(&encoded), state);

    let fallback = dock::decode_layout("invalid|payload");
    assert_eq!(fallback, DockLayoutState { split_pct: 50, zoomed_pane: None, active_tab: None });
}

#[test]
fn dock_tablist_uses_roving_tabindex_and_links_panel() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                dock::Root {
                    dock::Pane { id: "workspace",
                        dock::Header {
                            dock::TabList {
                                dock::Tab { active: false, "Files" }
                                dock::Tab { active: true, "Code" }
                            }
                        }
                        dock::Panel { "Editor body" }
                    }
                }
            }
        }),
        3,
    );
    assert!(html.contains(r#"role="tablist""#), "missing tablist: {html}");
    assert!(html.contains(r#"aria-orientation="horizontal""#), "missing orientation: {html}");
    assert!(html.contains(r#"tabindex="-1""#), "expected inactive tab tabindex=-1: {html}");
    assert!(html.contains(r#"tabindex="0""#), "expected active tab tabindex=0: {html}");
    assert!(html.contains(r#"aria-controls=""#), "expected aria-controls on active tab: {html}");
    assert!(html.contains(r#"aria-labelledby=""#), "expected aria-labelledby on panel: {html}");
}

#[test]
fn attachment_progressbar_always_has_accessible_name() {
    let default_html = render_element(rsx! {
        attachment::List {
            attachment::Item {
                attachment::Name { "report.pdf" }
                attachment::Progress { value: 45.0 }
            }
        }
    });
    assert!(
        default_html.contains(r#"role="progressbar""#)
            && default_html.contains(r#"aria-label="Upload progress""#),
        "expected default aria-label on progressbar: {default_html}"
    );

    let custom_html = render_element(rsx! {
        attachment::Progress { value: 80.0, aria_label: "Uploading report.pdf".to_owned() }
    });
    assert!(
        custom_html.contains(r#"aria-label="Uploading report.pdf""#),
        "expected custom aria-label on progressbar: {custom_html}"
    );
}

#[test]
fn stepper_renders_only_li_direct_children_and_updates_reactively() {
    #[component]
    fn Host() -> Element {
        let mut orient = use_signal(|| StepperOrientation::Horizontal);
        let mut step_num = use_signal(|| 0usize);
        use_effect(move || {
            if *orient.peek() == StepperOrientation::Horizontal {
                orient.set(StepperOrientation::Vertical);
                step_num.set(1);
            }
        });
        rsx! {
            stepper::Root { orientation: orient(), active_step: Some(1),
                stepper::Item { step: step_num(),
                    stepper::Trigger { stepper::Indicator { "1" } stepper::Title { "Plan" } }
                }
                stepper::Separator {}
                stepper::Item { step: 2,
                    stepper::Trigger { stepper::Title { "Ship" } }
                }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(
        html.contains(r#"data-slot="stepper" data-orientation="vertical""#),
        "expected reactive orientation: {html}"
    );
    assert!(html.contains(r#"aria-current="step""#), "expected reactive step active state: {html}");
    assert!(
        html.contains(
            r#"<li role="presentation" aria-hidden="true" data-slot="stepper-separator""#
        ),
        "separator must be <li role=presentation aria-hidden=true>: {html}"
    );
    assert!(
        !html.contains(r#"<span aria-hidden="true" data-slot="stepper-separator""#),
        "legacy <span> separator must not appear inside <ol>: {html}"
    );
}

#[test]
fn editor_status_omits_live_region_and_read_only_updates_reactively() {
    #[component]
    fn Host() -> Element {
        let mut ro = use_signal(|| false);
        use_effect(move || {
            if !*ro.peek() {
                ro.set(true);
            }
        });
        rsx! {
            editor::Root { value: Some("a\nb".to_owned()), read_only: ro(),
                editor::Body { editor::Gutter {} editor::Input {} }
                editor::Status {}
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(!html.contains(r#"role="status""#), "status bar must not spam role=status: {html}");
    assert!(!html.contains("aria-live"), "status bar must not spam aria-live: {html}");
    assert!(html.contains("readonly"), "expected reactive readonly attribute: {html}");
    assert!(html.contains("Ln 2, Col 2"), "expected cursor summary: {html}");
    assert_eq!(
        html.matches(r#"data-slot="editor-line-number""#).count(),
        2,
        "expected 2 gutter line numbers: {html}"
    );
}

#[test]
fn message_scroller_jump_button_hidden_from_tab_when_at_bottom() {
    let at_bottom = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                message_scroller::Root { default_at_bottom: true,
                    message_scroller::Viewport { message_scroller::List { "Msg" } }
                    message_scroller::JumpToBottom { "Latest" }
                }
            }
        }),
        2,
    );
    assert!(
        at_bottom.contains(r#"data-visible="false""#)
            && at_bottom.contains(r#"tabindex="-1""#)
            && at_bottom.contains(r#"aria-hidden="true""#)
            && at_bottom.contains("disabled"),
        "inactive jump button must be removed from tab order and AT tree: {at_bottom}"
    );
    let scrolled_up = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                message_scroller::Root { default_at_bottom: false,
                    message_scroller::Viewport { message_scroller::List { "Msg" } }
                    message_scroller::JumpToBottom { "Latest" }
                }
            }
        }),
        2,
    );
    assert!(
        scrolled_up.contains(r#"data-visible="true""#)
            && scrolled_up.contains(r#"tabindex="0""#)
            && !scrolled_up.contains(r#"aria-hidden="true""#),
        "active jump button must stay reachable by keyboard: {scrolled_up}"
    );
}

#[test]
fn pricing_toggle_sets_radiogroup_aria_and_roving_tabindex() {
    let annual_html = render_element(rsx! {
        pricing::BillingToggle { period: BillingPeriod::Annual }
    });
    assert!(annual_html.contains(r#"role="radiogroup""#), "missing radiogroup: {annual_html}");
    assert_eq!(annual_html.matches(r#"role="radio""#).count(), 2, "expected 2 radios");
    assert!(
        annual_html.contains(r#"aria-checked="false" tabindex="-1""#)
            && annual_html.contains(r#"aria-checked="true" tabindex="0""#),
        "expected roving tabindex matching active Annual radio: {annual_html}"
    );
}

#[test]
fn user_menu_and_scope_switcher_expose_valid_aria_ownership_and_roving() {
    let menu_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                user_menu::UserMenu {
                    default_open: true,
                    profile: UserProfileInfo::new("Ada Lovelace", "ada@example.com").role("Admin"),
                    items: vec![UserMenuItem::new("profile", "Profile"), UserMenuItem::new("prefs", "Preferences")],
                    on_sign_out: EventHandler::new(|()| {}),
                }
            }
        }),
        2,
    );
    let menu_pos = menu_html.find(r#"role="menu""#).unwrap_or(usize::MAX);
    let header_pos = menu_html.find(r#"data-slot="user-menu-header""#).unwrap_or(usize::MAX);
    assert!(header_pos < menu_pos, "user-menu-header must sit outside role=menu: {menu_html}");
    let menu_slice = menu_html.get(menu_pos..).unwrap_or("");
    assert!(menu_slice.contains(r#"role="separator""#), "expected separator: {menu_slice}");
    assert!(
        menu_slice.contains(r#"role="menuitem""#)
            && menu_slice.contains(r#"tabindex="0""#)
            && menu_slice.contains(r#"tabindex="-1""#),
        "expected roving tabindex across menuitems: {menu_slice}"
    );
    let switcher_html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                switcher::ScopeSwitcher {
                    default_open: true, active_id: "acme",
                    options: vec![ScopeOption::new("acme", "Acme"), ScopeOption::new("beta", "Beta")],
                }
            }
        }),
        2,
    );
    assert!(switcher_html.contains(r#"role="listbox""#), "missing listbox: {switcher_html}");
    assert!(
        switcher_html.contains(r#"aria-selected="true""#)
            && switcher_html.contains(r#"aria-selected="false""#)
            && switcher_html.contains(r#"tabindex="0""#)
            && switcher_html.contains(r#"tabindex="-1""#),
        "expected roving tabindex on scope options: {switcher_html}"
    );
}

#[test]
fn sound_provider_keeps_reactive_state_off_provider_element_and_skips_child_rerender() {
    let child_renders = Rc::new(Cell::new(0usize));
    #[component]
    fn RenderProbe(counter: Rc<Cell<usize>>) -> Element {
        counter.set(counter.get() + 1);
        rsx! { span { "child" } }
    }
    #[component]
    fn TriggerToggle() -> Element {
        let mut ctx = sound::use_sound();
        use_hook(move || ctx.toggle());
        rsx! {}
    }
    let mut dom = VirtualDom::new_with_props(
        |c: Rc<Cell<usize>>| {
            rsx! {
                sound::Provider { default_enabled: false,
                    RenderProbe { counter: c }
                    TriggerToggle {}
                    sound::Toggle { "Audio" }
                }
            }
        },
        child_renders.clone(),
    );
    dom.rebuild_in_place();
    dom.render_immediate(&mut NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains(r#"<div data-slot="sound-provider"><span"#)
            && !html.contains(r#"<div data-slot="sound-provider" data-sound-enabled"#),
        "reactive attributes must live on leaf span, not provider div: {html}"
    );
    assert!(html.contains(r#"data-sound-enabled="true""#), "expected toggled leaf state: {html}");
    assert_eq!(child_renders.get(), 1, "toggling sound must not re-render app children");
}

#[test]
fn resizable_supports_controlled_size_merge_attrs_and_reactive_bounds() {
    #[component]
    fn Host() -> Element {
        let mut orient = use_signal(|| resizable::Orientation::Horizontal);
        let mut size = use_signal(|| 30.0_f64);
        use_effect(move || {
            if *orient.peek() == resizable::Orientation::Horizontal {
                orient.set(resizable::Orientation::Vertical);
                size.set(60.0);
            }
        });
        rsx! {
            resizable::Group {
                orientation: orient(),
                size: Some(size()),
                min_size: 20.0,
                max_size: 80.0,
                class: "custom-group",
                resizable::Panel { primary: true, class: "custom-panel", "Top" }
                resizable::Handle { class: "custom-handle" }
                resizable::Panel { "Bottom" }
            }
        }
    }

    let html = render_after_ticks(VirtualDom::new(Host), 4);
    assert!(html.contains(r#"data-slot="resizable-group""#), "missing group slot: {html}");
    assert!(html.contains(r#"class="custom-group""#), "missing caller class: {html}");
    assert!(html.contains(r#"data-orientation="vertical""#), "expected vertical orient: {html}");
    assert!(html.contains(r#"aria-valuenow="60""#), "expected controlled size 60: {html}");
    assert!(html.contains("flex-basis: 60.0%;"), "expected primary panel flex-basis: {html}");
}

#[test]
fn message_actions_toolbar_uses_roving_tabindex() {
    let html = render_after_ticks(
        VirtualDom::new(|| {
            rsx! {
                message::Actions {
                    message::Action { "Copy" }
                    message::Action { "Retry" }
                }
            }
        }),
        2,
    );
    assert!(html.contains(r#"role="toolbar""#), "missing toolbar role: {html}");
    assert!(html.contains(r#"aria-orientation="horizontal""#), "missing toolbar orient: {html}");
    assert!(html.contains(r#"tabindex="0""#), "expected first action tabindex=0: {html}");
    assert!(html.contains(r#"tabindex="-1""#), "expected second action tabindex=-1: {html}");
}
