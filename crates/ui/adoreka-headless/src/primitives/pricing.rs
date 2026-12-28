//! Headless pricing billing-toggle and tier-card primitives.

use dioxus::prelude::keyboard_types::{Key, NamedKey};
use dioxus::prelude::*;

use crate::core::{RovingState, aria_bool, data_flag, use_roving_state};

/// Billing cadence selected for pricing displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BillingPeriod {
    /// Monthly recurring billing.
    #[default]
    Monthly,
    /// Annual recurring billing.
    Annual,
}

impl BillingPeriod {
    /// Returns the canonical lowercase period token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Monthly => "monthly",
            Self::Annual => "annual",
        }
    }
}

/// Pricing tier descriptor rendered by [`PricingCard`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PricingTier {
    /// Stable tier identifier passed to `on_select`.
    pub id: String,
    /// Display name (for example `"Pro"`).
    pub name: String,
    /// Formatted monthly price label.
    pub monthly_price: String,
    /// Formatted annual price label.
    pub annual_price: String,
    /// Optional short description.
    pub description: Option<String>,
    /// Optional billing unit label (for example `"/mo"`).
    pub unit: Option<String>,
    /// Optional highlight badge text.
    pub badge: Option<String>,
    /// Marks the tier as recommended/featured when `true`.
    pub highlighted: bool,
    /// Bullet feature descriptions.
    pub features: Vec<String>,
    /// Call-to-action button label.
    pub cta_label: Option<String>,
}

impl PricingTier {
    /// Creates a new pricing tier.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        monthly_price: impl Into<String>,
        annual_price: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            monthly_price: monthly_price.into(),
            annual_price: annual_price.into(),
            description: None,
            unit: None,
            badge: None,
            highlighted: false,
            features: Vec::new(),
            cta_label: None,
        }
    }

    /// Sets the tier description.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the billing unit label.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Sets the tier badge label.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Highlights the tier card when `true`.
    #[must_use]
    pub const fn highlighted(mut self, highlighted: bool) -> Self {
        self.highlighted = highlighted;
        self
    }

    /// Sets the included feature list.
    #[must_use]
    pub fn features(mut self, features: Vec<String>) -> Self {
        self.features = features;
        self
    }

    /// Sets the call-to-action button label.
    #[must_use]
    pub fn cta_label(mut self, label: impl Into<String>) -> Self {
        self.cta_label = Some(label.into());
        self
    }

    /// Returns the formatted price matching `period`.
    #[must_use]
    pub fn price_for(&self, period: BillingPeriod) -> &str {
        match period {
            BillingPeriod::Monthly => &self.monthly_price,
            BillingPeriod::Annual => &self.annual_price,
        }
    }
}

/// Accessible monthly/annual billing period toggle rendered as a `radiogroup`.
#[component]
pub fn BillingToggle(
    /// Currently selected billing period.
    period: BillingPeriod,
    /// Invoked whenever the user switches period.
    #[props(default)]
    on_change: Option<EventHandler<BillingPeriod>>,
    /// Label for the monthly choice.
    #[props(default = "Monthly".to_owned())]
    monthly_label: String,
    /// Label for the annual choice.
    #[props(default = "Annual".to_owned())]
    annual_label: String,
    /// Optional discount badge shown beside the annual option.
    #[props(default = Some("Save 20%".to_owned()))]
    annual_badge: Option<String>,
    /// Additional attributes forwarded to the radiogroup container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let monthly = period == BillingPeriod::Monthly;
    let annual = period == BillingPeriod::Annual;
    let roving = use_roving_state(usize::from(annual));
    let monthly_id = roving.item_id(0);
    let annual_id = roving.item_id(1);
    roving.sync_items(vec![(monthly_id.clone(), false), (annual_id.clone(), false)]);
    use_effect(use_reactive!(|(period,)| {
        roving.set_focused(usize::from(period == BillingPeriod::Annual));
    }));
    let monthly_tab = if roving.is_tab_stop(0) { "0" } else { "-1" };
    let annual_tab = if roving.is_tab_stop(1) { "0" } else { "-1" };

    rsx! {
        div {
            role: "radiogroup",
            "aria-label": "Billing period",
            "data-slot": "billing-toggle",
            "data-period": period.as_str(),
            ..attributes,
            button {
                id: "{monthly_id}",
                r#type: "button",
                role: "radio",
                aria_checked: aria_bool(monthly),
                tabindex: "{monthly_tab}",
                "data-slot": "billing-toggle-option",
                "data-period": "monthly",
                "data-active": data_flag(monthly),
                onmounted: move |evt| roving.register_mounted(0, evt.data()),
                onfocus: move |_| roving.set_focused(0),
                onkeydown: move |evt| handle_billing_key(&evt, 0, roving, on_change),
                onclick: move |_| {
                    roving.set_focused(0);
                    if let Some(handler) = on_change {
                        handler.call(BillingPeriod::Monthly);
                    }
                },
                {monthly_label}
            }
            button {
                id: "{annual_id}",
                r#type: "button",
                role: "radio",
                aria_checked: aria_bool(annual),
                tabindex: "{annual_tab}",
                "data-slot": "billing-toggle-option",
                "data-period": "annual",
                "data-active": data_flag(annual),
                onmounted: move |evt| roving.register_mounted(1, evt.data()),
                onfocus: move |_| roving.set_focused(1),
                onkeydown: move |evt| handle_billing_key(&evt, 1, roving, on_change),
                onclick: move |_| {
                    roving.set_focused(1);
                    if let Some(handler) = on_change {
                        handler.call(BillingPeriod::Annual);
                    }
                },
                {annual_label}
                if let Some(badge) = annual_badge {
                    span { "data-slot": "billing-toggle-badge", {badge} }
                }
            }
        }
    }
}

fn handle_billing_key(
    evt: &KeyboardEvent,
    index: usize,
    roving: RovingState,
    on_change: Option<EventHandler<BillingPeriod>>,
) {
    let target = match evt.key() {
        Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => roving.focus_move(index, 1, true),
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => roving.focus_move(index, -1, true),
        Key::Named(NamedKey::Home) => roving.focus_first(),
        Key::Named(NamedKey::End) => roving.focus_last(),
        _ => return,
    };
    evt.prevent_default();
    if let Some(handler) = on_change {
        handler.call(if target == 1 { BillingPeriod::Annual } else { BillingPeriod::Monthly });
    }
}

/// Semantic pricing tier card displaying price, features, and a selection button.
#[component]
pub fn PricingCard(
    /// Pricing tier definition to display.
    tier: PricingTier,
    /// Active billing period used to pick monthly vs. annual pricing.
    #[props(default)]
    period: BillingPeriod,
    /// Called with `tier.id` when the call-to-action button is activated.
    #[props(default)]
    on_select: Option<EventHandler<String>>,
    /// Additional attributes forwarded to the `<article>` element.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let price = tier.price_for(period).to_owned();
    let tier_id = tier.id.clone();
    let cta = tier.cta_label.unwrap_or_else(|| format!("Choose {}", tier.name));

    rsx! {
        article {
            "data-slot": "pricing-card",
            "data-highlighted": data_flag(tier.highlighted),
            "data-period": period.as_str(),
            ..attributes,
            div {
                "data-slot": "pricing-card-header",
                h3 { "data-slot": "pricing-card-name", {tier.name} }
                if let Some(badge) = tier.badge {
                    span { "data-slot": "pricing-card-badge", {badge} }
                }
            }
            if let Some(desc) = tier.description {
                p { "data-slot": "pricing-card-description", {desc} }
            }
            div {
                "data-slot": "pricing-card-price-row",
                span { "data-slot": "pricing-card-price", {price} }
                if let Some(unit) = tier.unit {
                    span { "data-slot": "pricing-card-unit", {unit} }
                }
            }
            if !tier.features.is_empty() {
                ul {
                    "data-slot": "pricing-card-features",
                    for feat in tier.features {
                        li { key: "{feat}", {feat} }
                    }
                }
            }
            button {
                r#type: "button",
                "data-slot": "pricing-card-cta",
                onclick: move |_| {
                    if let Some(handler) = on_select {
                        handler.call(tier_id.clone());
                    }
                },
                {cta}
            }
        }
    }
}
