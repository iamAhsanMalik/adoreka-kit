//! SSR tests for promoted base primitives (`badge`, `button`, `card`, `input`),
//! `StudioContextHeader`, and locked `ScopeSwitcher`.

use adoreka_headless::primitives::badge::{Badge, BadgeSize, BadgeVariant};
use adoreka_headless::primitives::button::{Button, ButtonSize, ButtonVariant, IconButton};
use adoreka_headless::primitives::card::{
    Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, CardVariant,
};
use adoreka_headless::primitives::input::{Input, InputSize, Textarea};
use adoreka_headless::primitives::sidebar_frame::{StudioContextHeader, StudioOption};
use adoreka_headless::primitives::switcher::{ScopeOption, ScopeSwitcher};
use dioxus::prelude::*;

#[test]
fn button_and_icon_button_render_semantics_and_loading() {
    let html = dioxus_ssr::render_element(rsx! {
        div {
            Button {
                variant: ButtonVariant::Danger,
                size: ButtonSize::Sm,
                loading: true,
                class: Some("custom-btn".to_owned()),
                "Delete"
            }
            IconButton {
                aria_label: "Close panel".to_owned(),
                variant: ButtonVariant::Outline,
                size: ButtonSize::Xs,
                "×"
            }
        }
    });
    assert!(html.contains(r#"data-slot="button""#));
    assert!(html.contains(r#"data-variant="danger""#));
    assert!(html.contains(r#"data-size="sm""#));
    assert!(html.contains(r#"aria-busy="true""#));
    assert!(html.contains("disabled"));
    assert!(html.contains("custom-btn"));
    assert!(html.contains(r#"data-slot="icon-button""#));
    assert!(html.contains(r#"aria-label="Close panel""#));
}

#[test]
fn badge_renders_variant_size_dot_and_remove_button() {
    #[component]
    fn View() -> Element {
        rsx! {
            Badge {
                variant: BadgeVariant::Success,
                size: BadgeSize::Sm,
                dot: true,
                remove_aria_label: "Dismiss Live".to_owned(),
                on_remove: move |()| {},
                "Live"
            }
        }
    }
    let mut vdom = VirtualDom::new(View);
    vdom.rebuild_in_place();
    let html = dioxus_ssr::render(&vdom);
    assert!(html.contains(r#"data-slot="badge""#));
    assert!(html.contains(r#"data-variant="success""#));
    assert!(html.contains(r#"data-size="sm""#));
    assert!(html.contains(r#"data-slot="badge-dot""#));
    assert!(html.contains(r#"data-slot="badge-remove""#));
    assert!(html.contains(r#"aria-label="Dismiss Live""#));
}

#[test]
fn card_subparts_render_expected_slots() {
    let html = dioxus_ssr::render_element(rsx! {
        Card { variant: CardVariant::Elevated,
            CardHeader {
                CardTitle { "Title" }
                CardDescription { "Subtitle" }
            }
            CardContent { "Body" }
            CardFooter { "Footer" }
        }
    });
    assert!(html.contains(r#"data-slot="card""#));
    assert!(html.contains(r#"data-variant="elevated""#));
    assert!(html.contains(r#"data-slot="card-header""#));
    assert!(html.contains(r#"data-slot="card-title""#));
    assert!(html.contains(r#"data-slot="card-description""#));
    assert!(html.contains(r#"data-slot="card-content""#));
    assert!(html.contains(r#"data-slot="card-footer""#));
}

#[test]
fn input_and_textarea_render_aria_and_size_attributes() {
    let html = dioxus_ssr::render_element(rsx! {
        div {
            Input {
                id: Some("email".to_owned()),
                size: InputSize::Sm,
                invalid: true,
                required: true,
                placeholder: Some("you@example.com".to_owned()),
            }
            Textarea {
                id: Some("bio".to_owned()),
                invalid: true,
                required: true,
                rows: Some(4),
            }
        }
    });
    assert!(html.contains(r#"data-slot="input""#));
    assert!(html.contains(r#"data-size="sm""#));
    assert!(html.contains(r#"aria-invalid="true""#));
    assert!(html.contains(r#"aria-required="true""#));
    assert!(html.contains(r#"data-slot="textarea""#));
}

#[test]
fn studio_context_header_handles_unlocked_collapsed_and_locked_states() {
    #[component]
    fn UnlockedView() -> Element {
        let studios = vec![
            StudioOption::new("editorial", "Editorial Studio").badge("12"),
            StudioOption::new("rank", "Rank Studio"),
        ];
        rsx! {
            StudioContextHeader {
                title: "Editorial Studio".to_owned(),
                active_id: "editorial".to_owned(),
                subtitle: Some("Switch Studio".to_owned()),
                studios,
                on_back: move |()| {},
                on_select_studio: move |_| {},
            }
        }
    }
    #[component]
    fn LockedView() -> Element {
        let studios = vec![
            StudioOption::new("editorial", "Editorial Studio").badge("12"),
            StudioOption::new("rank", "Rank Studio"),
        ];
        rsx! {
            StudioContextHeader {
                title: "Client Site".to_owned(),
                locked: true,
                studios,
                on_back: move |()| {},
                on_select_studio: move |_| {},
            }
        }
    }

    let mut vdom_unlocked = VirtualDom::new(UnlockedView);
    vdom_unlocked.rebuild_in_place();
    let unlocked = dioxus_ssr::render(&vdom_unlocked);
    assert!(unlocked.contains(r#"data-slot="studio-context-header""#));
    assert!(unlocked.contains(r#"data-slot="studio-context-back""#));
    assert!(unlocked.contains(r#"aria-haspopup="menu""#));
    assert!(unlocked.contains(r#"aria-expanded="false""#));

    let collapsed = dioxus_ssr::render_element(rsx! {
        StudioContextHeader {
            title: "Editorial Studio".to_owned(),
            collapsed: true,
        }
    });
    assert!(collapsed.contains(r#"data-collapsed="""#));
    assert!(collapsed.contains("←"), "collapsed back button should show fallback arrow");
    assert!(collapsed.contains(">E<"), "collapsed header without icon should show studio initial");
    assert!(collapsed.contains("disabled"), "back button without on_back should be disabled");
    assert!(!collapsed.contains(r#"data-slot="studio-context-trigger""#));

    let no_menu = dioxus_ssr::render_element(rsx! {
        StudioContextHeader {
            title: "Solo Studio".to_owned(),
            menu_aria_label: "Change workspace studio".to_owned(),
        }
    });
    assert!(no_menu.contains(r#"data-slot="studio-context-trigger""#));
    assert!(no_menu.contains("disabled"), "trigger without menu should be disabled");

    let mut vdom_locked = VirtualDom::new(LockedView);
    vdom_locked.rebuild_in_place();
    let locked = dioxus_ssr::render(&vdom_locked);
    assert!(locked.contains(r#"data-locked="""#));
    assert!(!locked.contains(r#"aria-haspopup="menu""#));
    assert!(!locked.contains(r#"data-slot="studio-context-menu""#));
}

#[test]
fn scope_switcher_locked_suppresses_popover_and_disables_trigger() {
    let html = dioxus_ssr::render_element(rsx! {
        ScopeSwitcher {
            options: vec![
                ScopeOption::new("client-a", "Client A").domain("client-a.com"),
                ScopeOption::new("client-b", "Client B").domain("client-b.com"),
            ],
            active_id: "client-a".to_owned(),
            default_open: true,
            locked: true,
        }
    });
    assert!(html.contains(r#"data-slot="scope-switcher""#));
    assert!(html.contains(r#"data-locked="""#));
    assert!(html.contains("disabled"));
    assert!(!html.contains(r#"aria-haspopup="listbox""#));
    assert!(!html.contains(r#"data-slot="scope-switcher-popover""#));

    let no_actions = dioxus_ssr::render_element(rsx! {
        ScopeSwitcher {
            options: vec![ScopeOption::new("a", "Alpha")],
            active_id: "a".to_owned(),
            default_open: true,
        }
    });
    assert!(no_actions.contains(r#"data-slot="scope-switcher-popover""#));
    assert!(
        !no_actions.contains(r#"data-slot="scope-switcher-actions""#),
        "empty footer actions wrapper must not render"
    );
}

#[test]
fn compound_root_aliases_work_across_promoted_base_primitives() {
    use adoreka_headless::{
        Badge as BadgeAlias, Button as ButtonAlias, Card as CardAlias, Input as InputAlias,
    };

    let html = dioxus_ssr::render_element(rsx! {
        CardAlias::Root {
            BadgeAlias::Root { "New" }
            InputAlias::Root { placeholder: Some("Name".to_owned()) }
            ButtonAlias::Root { "Save" }
        }
    });
    assert!(html.contains(r#"data-slot="card""#));
    assert!(html.contains(r#"data-slot="badge""#));
    assert!(html.contains(r#"data-slot="input""#));
    assert!(html.contains(r#"data-slot="button""#));
}
