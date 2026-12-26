//! Static API reference specs for all 5 styled primitives in `adoreka-components`.

use dx_docs_kit::prelude::*;

use crate::charts_data::{DataAttrRow, KeyRow};
use crate::pages::ui::doc_shell::ComponentDocSpec;

pub const BUTTON_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Styled Primitives · adoreka-components",
    title: "Button & IconButton",
    description: "Accessible styled button wrappers with 5 semantic variants, 4 sizes, aria-busy loading, and square IconButton.",
    badge: Some("5×4"),
    styled_code: "use adoreka_kit::styled::*;\n\nrsx! { Button { variant: ButtonVariant::Primary, size: ButtonSize::Md, \"Save\" } }",
    headless_code: "rsx! { button { r#type: \"button\", \"Save\" } }",
    anatomy: "Button { variant, size, loading, disabled, \"Label\" }\nIconButton { aria_label, variant, size, \"↺\" }",
    parts: &[
        PartRow { name: "Button", role: "button", desc: "Primary text/icon action button." },
        PartRow {
            name: "IconButton",
            role: "button",
            desc: "Square icon-only button requiring aria_label.",
        },
    ],
    props: &[
        PropRow {
            name: "variant",
            ty: "ButtonVariant",
            default: "Primary",
            desc: "Semantic visual variant.",
        },
        PropRow { name: "size", ty: "ButtonSize", default: "Md", desc: "Control height token." },
        PropRow {
            name: "loading",
            ty: "bool",
            default: "false",
            desc: "Sets aria-busy=\"true\" and disables clicks.",
        },
        PropRow { name: "disabled", ty: "bool", default: "false", desc: "Disables interaction." },
    ],
    variants_info: &[
        PropRow {
            name: "ButtonVariant",
            ty: "enum",
            default: "Primary",
            desc: "Primary | Secondary | Outline | Ghost | Danger",
        },
        PropRow { name: "ButtonSize", ty: "enum", default: "Md", desc: "Xs | Sm | Md | Lg" },
    ],
    data_attrs: &[
        DataAttrRow {
            attr: "data-slot",
            values: "button | icon-button",
            target: "button",
            desc: "Canonical styling slot.",
        },
        DataAttrRow {
            attr: "data-variant",
            values: "primary..danger",
            target: "button",
            desc: "Active semantic tone.",
        },
        DataAttrRow {
            attr: "data-size",
            values: "xs | sm | md | lg",
            target: "button",
            desc: "Active height preset.",
        },
    ],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "button",
        behavior: "Activates button handler.",
    }],
    a11y_notes: "Uses native <button> with explicit :focus-visible outline (WCAG 2.4.7). IconButton requires aria_label.",
};

pub const BADGE_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Styled Primitives · adoreka-components",
    title: "Badge",
    description: "Compact status and tag badge with 8 WCAG AA tone variants, 2 sizes, optional dot indicator, and remove button.",
    badge: Some("8 variants"),
    styled_code: "use adoreka_kit::styled::*;\n\nrsx! { Badge { variant: BadgeVariant::Success, dot: true, \"Live\" } }",
    headless_code: "rsx! { span { \"Live\" } }",
    anatomy: "Badge { variant, size, dot, on_remove, \"Live\" }",
    parts: &[PartRow {
        name: "Badge",
        role: "span",
        desc: "Inline badge with dot and optional remove action.",
    }],
    props: &[
        PropRow { name: "variant", ty: "BadgeVariant", default: "Neutral", desc: "Semantic tone." },
        PropRow { name: "size", ty: "BadgeSize", default: "Md", desc: "Sm or Md padding." },
        PropRow { name: "dot", ty: "bool", default: "false", desc: "Renders leading status dot." },
        PropRow {
            name: "on_remove",
            ty: "Option<EventHandler<()>>",
            default: "None",
            desc: "Shows removable close button.",
        },
    ],
    variants_info: &[
        PropRow {
            name: "BadgeVariant",
            ty: "enum",
            default: "Neutral",
            desc: "Neutral | Accent | Success | Warning | Danger | Info | Ai | Outline",
        },
        PropRow { name: "BadgeSize", ty: "enum", default: "Md", desc: "Sm | Md" },
    ],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "badge | badge-dot | badge-label | badge-remove",
        target: "span/button",
        desc: "Inner badge slots.",
    }],
    keys: &[KeyRow {
        key: "Enter / Space",
        scope: "badge-remove",
        behavior: "Triggers on_remove callback.",
    }],
    a11y_notes: "All 8 tones meet WCAG 2.2 AA 4.5:1 contrast in both Light and Dark themes.",
};

pub const CARD_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Styled Primitives · adoreka-components",
    title: "Card",
    description: "Composable 6-part surface container with 4 elevation/border variants.",
    badge: Some("4 variants"),
    styled_code: "use adoreka_kit::styled::*;\n\nrsx! { Card { variant: CardVariant::Elevated, CardHeader { CardTitle { \"KPI\" } } CardContent { \"42\" } } }",
    headless_code: "rsx! { div { h3 { \"KPI\" } p { \"42\" } } }",
    anatomy: "Card { CardHeader { CardTitle {} CardDescription {} } CardContent {} CardFooter {} }",
    parts: &[
        PartRow { name: "Card", role: "div", desc: "Outer bordered/elevated container." },
        PartRow {
            name: "CardHeader / Title / Description",
            role: "div/h3/p",
            desc: "Heading block.",
        },
        PartRow { name: "CardContent / Footer", role: "div", desc: "Body and bottom action rail." },
    ],
    props: &[PropRow {
        name: "variant",
        ty: "CardVariant",
        default: "Default",
        desc: "Surface treatment.",
    }],
    variants_info: &[PropRow {
        name: "CardVariant",
        ty: "enum",
        default: "Default",
        desc: "Default | Elevated | Subtle | Outline",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "card | card-header | card-title | card-description | card-content | card-footer",
        target: "div",
        desc: "Structural card slots.",
    }],
    keys: &[],
    a11y_notes: "Pure semantic container with zero hidden focus traps or contrast overrides.",
};

pub const INPUT_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Styled Primitives · adoreka-components",
    title: "Input & Textarea",
    description: "Styled text input (3 control height presets) and resizable multi-line Textarea with invalid/disabled states.",
    badge: Some("3 sizes"),
    styled_code: "use adoreka_kit::styled::*;\n\nrsx! { Input { size: InputSize::Md, invalid: false, placeholder: \"Email\" } }",
    headless_code: "rsx! { input { r#type: \"text\", placeholder: \"Email\" } }",
    anatomy: "Input { size, invalid, required, disabled }\nTextarea { invalid, required, disabled }",
    parts: &[
        PartRow { name: "Input", role: "textbox", desc: "Single-line native input." },
        PartRow { name: "Textarea", role: "textbox", desc: "Multi-line resizable input." },
    ],
    props: &[
        PropRow { name: "size", ty: "InputSize", default: "Md", desc: "Height preset." },
        PropRow {
            name: "invalid",
            ty: "bool",
            default: "false",
            desc: "Sets aria-invalid and danger border.",
        },
        PropRow { name: "required", ty: "bool", default: "false", desc: "Sets aria-required." },
    ],
    variants_info: &[PropRow {
        name: "InputSize",
        ty: "enum",
        default: "Md",
        desc: "Sm | Md | Lg",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-slot",
        values: "input | textarea",
        target: "input/textarea",
        desc: "Styled input slots.",
    }],
    keys: &[],
    a11y_notes: "Pair with label::Root or form_field::FormField for explicit accessible naming.",
};

pub const THEME_SPEC: ComponentDocSpec = ComponentDocSpec {
    category: "Styled Primitives · adoreka-components",
    title: "AdorekaTheme & AdorekaStyles",
    description: "Injects all 5 layered CSS sheets (@layer adoreka.tokens, adoreka.components;) and scopes Light/Dark + Density tokens.",
    badge: Some("Tokens"),
    styled_code: "use adoreka_kit::styled::*;\n\nrsx! { AdorekaStyles {} AdorekaTheme { theme: ThemeMode::Dark, density: UiDensity::Compact, /* app */ } }",
    headless_code: "// Omit AdorekaStyles when building with --features ui only.",
    anatomy: "AdorekaStyles { include_enterprise: true }\nAdorekaTheme { theme, density, children }",
    parts: &[
        PartRow {
            name: "AdorekaStyles",
            role: "style",
            desc: "Emits tokens, core, navigation, data, and enterprise layers.",
        },
        PartRow {
            name: "AdorekaTheme",
            role: "div",
            desc: "Scopes data-theme and data-density custom properties.",
        },
    ],
    props: &[
        PropRow {
            name: "theme",
            ty: "ThemeMode",
            default: "Light",
            desc: "Light, Dark, or System.",
        },
        PropRow {
            name: "density",
            ty: "UiDensity",
            default: "Comfortable",
            desc: "Comfortable (42px) or Compact (34px).",
        },
        PropRow {
            name: "include_enterprise",
            ty: "bool",
            default: "true",
            desc: "Include enterprise shell CSS layer.",
        },
    ],
    variants_info: &[PropRow {
        name: "UiDensity",
        ty: "enum",
        default: "Comfortable",
        desc: "Comfortable | Compact",
    }],
    data_attrs: &[DataAttrRow {
        attr: "data-theme / data-density",
        values: "light|dark / comfortable|compact",
        target: "div",
        desc: "Scoped token overrides.",
    }],
    keys: &[],
    a11y_notes: "All layers enforce zero !important, @supports Blitz guards, and WCAG 2.2 AA contrast.",
};
