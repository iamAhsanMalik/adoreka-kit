//! Unit and SSR WAI-ARIA tests for the 28 enterprise headless primitives.

use adoreka_headless::{
    BillingPeriod, ChoiceCardOption, CommandItem, ConfirmTone, DropzoneFile, DropzoneFileStatus,
    FilterPillOption, HeaderBreadcrumb, LanguageOption, LightboxItem, MobileNavItem,
    NotificationItem, NotificationKind, PageHeaderVariant, PricingTier, ScopeOption,
    SidebarNavItem, SidebarNavSection, SplitButtonItem, StatTrend, ThemeMode, ThemeToggleVariant,
    TimelineItem, TimelineTone, UserMenuItem, UserProfileInfo, app_shell, can_add_tag,
    choice_cards, code_block, command_palette, confirm_dialog, copy_button, copy_to_clipboard,
    default_languages, empty_state, evaluate_password_strength, file_dropzone,
    filter_command_items, filter_languages, filter_scopes, filter_toolbar, form_field,
    language_switcher, loading_state, media_lightbox, mobile_bottom_nav, notifications,
    page_header, pagination_bounds, password_input, pricing, sidebar_frame,
    sparkline_polyline_points, split_button, stat_card, switcher, table_pagination, tag_input,
    theme_toggle, timeline, topbar_frame, unread_notification_count, user_menu,
};
use dioxus::prelude::*;

#[test]
fn pure_helpers_behave_as_expected() {
    assert!(!copy_to_clipboard("sample"));

    assert_eq!(evaluate_password_strength(""), 0);
    let weak = ('a'..='d').collect::<String>();
    assert_eq!(evaluate_password_strength(&weak), 0);
    let strong =
        format!("{}{}12!", ('a'..='e').collect::<String>(), ('A'..='C').collect::<String>());
    assert_eq!(evaluate_password_strength(&strong), 4);

    assert_eq!(pagination_bounds(1, 10, 0), (1, 0, 0));
    assert_eq!(pagination_bounds(2, 10, 25), (3, 11, 20));
    assert_eq!(pagination_bounds(9, 10, 25), (3, 21, 25));

    let tags = vec!["rust".to_owned()];
    assert_eq!(can_add_tag(&tags, "  dioxus, ", None, false), Some("dioxus".to_owned()));
    assert_eq!(can_add_tag(&tags, "RUST", None, false), None);
    assert_eq!(can_add_tag(&tags, "new", Some(1), true), None);

    let pts = sparkline_polyline_points(&[10.0, 20.0, 15.0], 100.0, 30.0);
    assert!(pts.contains(' '));
    assert_eq!(sparkline_polyline_points(&[1.0], 100.0, 30.0), "");

    let tier = PricingTier::new("pro", "Pro", "$29", "$24");
    assert_eq!(tier.price_for(BillingPeriod::Monthly), "$29");
    assert_eq!(tier.price_for(BillingPeriod::Annual), "$24");

    let langs = default_languages();
    assert!(langs.iter().any(|l| l.code == "ar" && l.rtl));
    assert_eq!(filter_languages(&langs, "urdu").len(), 1);
    assert_eq!(filter_languages(&langs, "").len(), langs.len());

    let cmds = vec![CommandItem::new("open", "Open Settings", "Nav").subtitle("Theme & prefs")];
    assert_eq!(filter_command_items(&cmds, "theme").len(), 1);
    assert_eq!(filter_command_items(&cmds, "missing").len(), 0);

    let notes = vec![
        NotificationItem::new("1", "Deployed", "1m").unread(true),
        NotificationItem::new("2", "Archived", "2d").unread(false),
    ];
    assert_eq!(unread_notification_count(&notes), 1);

    let profile = UserProfileInfo::new("Ada Lovelace", "ada@example.com");
    assert_eq!(profile.resolved_initials(), "AL");
    assert_eq!(profile.initials("AD").resolved_initials(), "AD");

    let scopes = vec![ScopeOption::new("s1", "Acme").domain("acme.example")];
    assert_eq!(filter_scopes(&scopes, "acme.example").len(), 1);
    assert_eq!(filter_scopes(&scopes, "other").len(), 0);
}

#[test]
fn ssr_renders_controls_and_form_composites() {
    #[component]
    fn App() -> Element {
        let sample_val = ('a'..='f').collect::<String>();
        rsx! {
            copy_button::CopyButton { text: "hello" }
            split_button::SplitButton {
                label: "Publish",
                items: vec![SplitButtonItem::new("draft", "Save draft")],
            }
            empty_state::EmptyState { title: "No records", description: "Try another filter." }
            loading_state::LoadingState { label: "Fetching..." }
            loading_state::Skeleton { width: "8rem", height: "1rem", rounded: true }
            theme_toggle::ThemeToggle {
                default_mode: ThemeMode::Dark,
                toggle_variant: ThemeToggleVariant::Segmented,
            }
            confirm_dialog::ConfirmDialog {
                open: true,
                title: "Delete item?",
                tone: ConfirmTone::Danger,
            }
            file_dropzone::FileDropzone {
                files: vec![DropzoneFile::new("report.csv").status(DropzoneFileStatus::Uploaded)],
            }
            form_field::FormField {
                for_id: "email",
                label: "Email",
                error: "Required",
                character_count: (4, Some(20)),
                input { id: "email" }
            }
            password_input::PasswordInput {
                value: sample_val,
                show_strength: true,
            }
            choice_cards::ChoiceCards {
                value: "a",
                options: vec![
                    ChoiceCardOption::new("a", "Starter").badge("Free"),
                    ChoiceCardOption::new("b", "Team"),
                ],
            }
            code_block::CodeBlock {
                code: "let answer = 42;",
                language: "rust",
                title: "main.rs",
                show_line_numbers: true,
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    assert!(html.contains(r#"data-slot="copy-button""#));
    assert!(html.contains(r#"aria-haspopup="menu""#));
    assert!(html.contains(r#"data-slot="empty-state""#));
    assert!(html.contains(r#"data-slot="loading-state""#));
    assert!(html.contains(r#"role="status""#));
    assert!(html.contains(r#"data-slot="skeleton""#));
    assert!(html.contains(r#"data-variant="segmented""#));
    assert!(html.contains(r#"role="alertdialog""#));
    assert!(html.contains(r#"aria-modal="true""#));
    assert!(html.contains(r#"data-slot="file-dropzone""#));
    assert!(html.contains(r#"role="alert""#));
    assert!(html.contains(r#"role="meter""#));
    assert!(html.contains(r#"role="radiogroup""#));
    assert!(html.contains(r#"aria-checked="true""#));
    assert!(html.contains(r#"data-slot="code-block""#));
}

#[test]
fn ssr_renders_display_media_and_shell_primitives() {
    #[component]
    fn App() -> Element {
        rsx! {
            filter_toolbar::FilterToolbar {
                query: "dx",
                primary_items: vec![FilterPillOption::new("all", "All")],
                active_primary: "all",
            }
            table_pagination::TablePaginationBar { page: 2, page_size: 10, total_items: 42 }
            tag_input::TagInput { tags: vec!["rust".to_owned()] }
            stat_card::StatCard {
                label: "Latency",
                value: "18ms",
                delta: "-4ms",
                trend: StatTrend::Up,
                sparkline: vec![22.0, 20.0, 18.0],
            }
            timeline::Timeline {
                items: vec![TimelineItem::new("t1", "Release", "Now").tone(TimelineTone::Success)],
            }
            media_lightbox::MediaLightbox {
                open: true,
                items: vec![
                    LightboxItem::image("https://example.com/a.png").title("Preview").alt("Chart"),
                ],
            }
            pricing::BillingToggle { period: BillingPeriod::Annual }
            pricing::PricingCard {
                tier: PricingTier::new("pro", "Pro", "$20", "$16")
                    .highlighted(true)
                    .features(vec!["Unlimited".to_owned()]),
                period: BillingPeriod::Annual,
            }
            language_switcher::LanguageSwitcher {
                value: "en",
                default_open: true,
                options: vec![LanguageOption::new("en", "English", "English")],
            }
            app_shell::AppShell {
                mobile_menu_open: true,
                topbar: rsx! {
                    topbar_frame::TopbarFrame {
                        mobile_title: "Overview",
                        show_mobile_menu_button: true,
                    }
                },
                sidebar: rsx! {
                    sidebar_frame::SidebarFrame {
                        sections: vec![SidebarNavSection::new(
                            "main",
                            vec![SidebarNavItem::new("home", "Home").active(true)],
                        )],
                    }
                },
                bottom_nav: rsx! {
                    mobile_bottom_nav::MobileBottomNav {
                        items: vec![MobileNavItem::without_icon("home", "Home").active(true)],
                    }
                },
                page_header::PageHeader {
                    variant: PageHeaderVariant::Standard,
                    title: "Dashboard",
                    breadcrumbs: vec![HeaderBreadcrumb::new("root", "Home")],
                }
            }
            command_palette::CommandPaletteFrame {
                open: true,
                items: vec![CommandItem::new("cmd1", "New file", "Files")],
            }
            notifications::NotificationPopover {
                default_open: true,
                items: vec![
                    NotificationItem::new("n1", "Alert", "Now").kind(NotificationKind::Warning),
                ],
            }
            user_menu::UserMenu {
                default_open: true,
                profile: UserProfileInfo::new("Ada", "ada@example.com"),
                items: vec![UserMenuItem::new("profile", "Profile")],
            }
            switcher::ScopeSwitcher {
                default_open: true,
                active_id: "acme",
                options: vec![ScopeOption::new("acme", "Acme")],
            }
        }
    }

    let html = dioxus_ssr::render_element(rsx! { App {} });
    for expected in [
        r#"role="search""#,
        r#"aria-label="Pagination""#,
        r#"data-slot="tag-input""#,
        r#"data-slot="stat-card""#,
        r#"data-slot="timeline""#,
        r#"data-slot="media-lightbox""#,
        r#"alt="Chart""#,
        r#"data-slot="billing-toggle""#,
        r#"data-slot="pricing-card""#,
        r#"data-slot="language-switcher""#,
        r#"data-slot="app-shell""#,
        r#"role="banner""#,
        r#"data-slot="sidebar-frame""#,
        r#"data-slot="mobile-bottom-nav""#,
        r#"data-slot="page-header""#,
        r#"data-slot="command-palette""#,
        r#"data-slot="notification-popover""#,
        r#"data-slot="user-menu""#,
        r#"data-slot="scope-switcher""#,
    ] {
        assert!(html.contains(expected), "missing expected markup: {expected}");
    }
}
