//! Live interactive demos for Data Display (part 2: remaining 7 primitives).

use std::collections::HashSet;

use adoreka_kit::ui::marker::{self, MarkerVariant};
use adoreka_kit::ui::pricing::{BillingPeriod, BillingToggle, PricingCard, PricingTier};
use adoreka_kit::ui::stat_card::{StatCard, StatTrend};
use adoreka_kit::ui::timeline::{Timeline, TimelineItem, TimelineTone};
use adoreka_kit::ui::{text_view, tree_view, virtual_list};
use dioxus::prelude::*;

pub fn render_marker(_s: bool) -> Element {
    rsx! {
        div { style: "display: flex; gap: 0.5rem; flex-wrap: wrap;",
            for (lbl, variant, icon) in [
                ("Default", MarkerVariant::Default, "•"),
                ("Info", MarkerVariant::Info, "i"),
                ("Success", MarkerVariant::Success, "✓"),
                ("Warning", MarkerVariant::Warning, "!"),
                ("Destructive", MarkerVariant::Destructive, "×"),
            ] {
                marker::Root { key: "{lbl}", variant,
                    marker::Icon { "{icon}" }
                    marker::Label { "{lbl}" }
                    marker::Badge { "v1" }
                }
            }
        }
    }
}

pub fn render_pricing(_s: bool) -> Element {
    rsx! { PricingDemo {} }
}

#[component]
fn PricingDemo() -> Element {
    let mut period = use_signal(|| BillingPeriod::Monthly);
    let mut chosen = use_signal(|| "None".to_owned());
    let tiers = vec![
        PricingTier::new("starter", "Starter", "$0", "$0")
            .description("Open-source headless primitives.")
            .unit("/mo")
            .features(vec!["105 UI primitives".to_owned(), "SVG Charts".to_owned()])
            .cta_label("Get started"),
        PricingTier::new("pro", "Pro", "$29", "$24")
            .description("Enterprise analytics & support.")
            .unit("/mo")
            .badge("Popular")
            .highlighted(true)
            .features(vec!["All Starter features".to_owned(), "Priority SLA".to_owned()])
            .cta_label("Upgrade"),
    ];
    let cur = *period.read();
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 1rem;",
            div { style: "display: flex; align-items: center; gap: 1rem; flex-wrap: wrap;",
                BillingToggle {
                    period: cur,
                    on_change: move |next| period.set(next),
                    monthly_label: "Monthly".to_owned(),
                    annual_label: "Annual".to_owned(),
                    annual_badge: Some("Save 17%".to_owned()),
                }
                span { style: "font-size: 0.75rem; color: var(--kit-fg-muted);", "Selected: {chosen}" }
            }
            div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 0.75rem;",
                for tier in tiers {
                    PricingCard {
                        key: "{tier.id}",
                        tier,
                        period: cur,
                        on_select: move |id| chosen.set(id),
                    }
                }
            }
        }
    }
}

pub fn render_stat_card(_s: bool) -> Element {
    rsx! {
        div { style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 0.75rem;",
            StatCard {
                label: "Active Users".to_owned(),
                value: "48,290".to_owned(),
                delta: Some("+14.2%".to_owned()),
                trend: StatTrend::Up,
                subtitle: Some("vs. last 30 days".to_owned()),
                sparkline: Some(vec![18.0, 22.0, 20.0, 27.0, 31.0, 35.0, 42.0]),
            }
            StatCard {
                label: "Error Rate".to_owned(),
                value: "0.18%".to_owned(),
                delta: Some("-0.04%".to_owned()),
                trend: StatTrend::Down,
                subtitle: Some("p99 latency 42 ms".to_owned()),
                sparkline: Some(vec![0.32, 0.29, 0.25, 0.22, 0.20, 0.19, 0.18]),
            }
            StatCard {
                label: "Uptime".to_owned(),
                value: "99.98%".to_owned(),
                delta: Some("0.00%".to_owned()),
                trend: StatTrend::Neutral,
                subtitle: Some("Global edge".to_owned()),
                sparkline: Some(vec![99.95, 99.97, 99.96, 99.98, 99.99, 99.98, 99.98]),
            }
        }
    }
}

pub fn render_text_view(_s: bool) -> Element {
    rsx! {
        text_view::Root {
            text_view::Content {
                source: "Pure-Rust rich text prose paired with an inline code block below.".to_owned(),
            }
            text_view::CodeBlock {
                language: Some("rust".to_owned()),
                "let ready = true;"
            }
        }
    }
}

pub fn render_timeline(_s: bool) -> Element {
    let items = vec![
        TimelineItem::new("1", "Workspace initialized", "09:00")
            .description("Scaffolded crates and guardrails.")
            .actor("CI")
            .tone(TimelineTone::Neutral),
        TimelineItem::new("2", "CSS coverage verified", "09:18")
            .actor("Reviewer")
            .tone(TimelineTone::Info),
        TimelineItem::new("3", "Playwright Axe sweep passed", "09:42")
            .description("0 violations across light and dark themes.")
            .actor("QA")
            .tone(TimelineTone::Success),
        TimelineItem::new("4", "Bundle size approaching budget", "10:05")
            .tone(TimelineTone::Warning),
        TimelineItem::new("5", "Retryable webhook timeout", "10:12").tone(TimelineTone::Danger),
    ];
    rsx! {
        Timeline { items, aria_label: "Release activity timeline".to_owned() }
    }
}

pub fn render_tree_view(_s: bool) -> Element {
    rsx! { TreeViewDemo {} }
}

#[component]
fn TreeViewDemo() -> Element {
    let mut selected = use_signal(|| "None".to_owned());
    let expanded = HashSet::from(["src".to_owned()]);
    rsx! {
        div { style: "display: flex; flex-direction: column; gap: 0.5rem;",
            tree_view::Root {
                default_expanded: expanded,
                aria_label: "Project files".to_owned(),
                on_select: move |id| selected.set(id),
                tree_view::Item { id: "src".to_owned(), level: 1,
                    tree_view::Trigger {
                        tree_view::Indicator { "▸" }
                        "src/"
                    }
                    tree_view::Content {
                        tree_view::Item { id: "lib".to_owned(), level: 2,
                            tree_view::Trigger { "lib.rs" }
                        }
                        tree_view::Item { id: "mod".to_owned(), level: 2,
                            tree_view::Trigger { "mod.rs" }
                        }
                    }
                }
                tree_view::Item { id: "cargo".to_owned(), level: 1,
                    tree_view::Trigger { "Cargo.toml" }
                }
            }
            span { style: "font-size: 0.75rem; color: var(--kit-fg-muted);", "Selected node: {selected}" }
        }
    }
}

pub fn render_virtual_list(_s: bool) -> Element {
    rsx! {
        virtual_list::Root {
            total_items: 5_000,
            item_height: 36.0,
            viewport_height: 216.0,
            overscan: 3,
            aria_label: "Virtualized 5,000-row list",
            render_item: Callback::new(|idx: usize| {
                rsx! {
                    div {
                        style: "display: flex; justify-content: space-between; padding: 0.5rem 0.75rem; font-size: 0.8125rem; border-bottom: 1px solid var(--kit-border);",
                        span { "Row #{idx}" }
                        span { style: "color: var(--kit-fg-muted);", "Windowed" }
                    }
                }
            }),
        }
    }
}
