//! Semantic Lucide-style navigation icon mappings for every UI pillar page.

use dx_docs_kit::prelude::NavIcon;

const UI_NAV_ICONS: &[(&str, NavIcon)] = &[
    // Base UI pillar pages
    ("ui-overview", NavIcon::Layers),
    ("ui-forms", NavIcon::ClipboardList),
    ("ui-enterprise", NavIcon::Layout),
    ("ui-api", NavIcon::ShieldCheck),
    // Styled Primitives (5)
    ("ui-button", NavIcon::MousePointerClick),
    ("ui-badge", NavIcon::Tag),
    ("ui-card", NavIcon::SquareStack),
    ("ui-input", NavIcon::Type),
    ("ui-theme-styled", NavIcon::Palette),
    // Actions & Forms (17)
    ("ui-checkbox", NavIcon::CheckSquare),
    ("ui-choice-cards", NavIcon::SquareStack),
    ("ui-copy-button", NavIcon::ClipboardList),
    ("ui-field", NavIcon::Type),
    ("ui-fieldset", NavIcon::Layers),
    ("ui-form-field", NavIcon::FileText),
    ("ui-label", NavIcon::Tag),
    ("ui-number-field", NavIcon::Hash),
    ("ui-otp-input", NavIcon::KeyRound),
    ("ui-password-input", NavIcon::KeyRound),
    ("ui-radio-group", NavIcon::CircleDot),
    ("ui-rating", NavIcon::Star),
    ("ui-slider", NavIcon::Sliders),
    ("ui-split-button", NavIcon::MousePointerClick),
    ("ui-switch", NavIcon::ToggleLeft),
    ("ui-toggle", NavIcon::ToggleLeft),
    ("ui-toggle-group", NavIcon::Sliders),
    // Selection & Search (9)
    ("ui-search-field", NavIcon::Search),
    ("ui-combobox", NavIcon::ChevronDown),
    ("ui-command", NavIcon::Terminal),
    ("ui-file-dropzone", NavIcon::Upload),
    ("ui-filter-toolbar", NavIcon::Sliders),
    ("ui-listbox", NavIcon::Rows),
    ("ui-select", NavIcon::ChevronDown),
    ("ui-tag-group", NavIcon::Tag),
    ("ui-tag-input", NavIcon::Tag),
    // Date, Time & Color (4)
    ("ui-calendar", NavIcon::Calendar),
    ("ui-color-picker", NavIcon::Pipette),
    ("ui-date-picker", NavIcon::Calendar),
    ("ui-time-field", NavIcon::Clock),
    // Overlays & Dialogs (11)
    ("ui-alert-dialog", NavIcon::AlertTriangle),
    ("ui-command-palette", NavIcon::Terminal),
    ("ui-confirm-dialog", NavIcon::AlertTriangle),
    ("ui-context-menu", NavIcon::Menu),
    ("ui-dialog", NavIcon::Window),
    ("ui-drawer", NavIcon::PanelRight),
    ("ui-hover-card", NavIcon::Info),
    ("ui-media-lightbox", NavIcon::Maximize),
    ("ui-popover", NavIcon::MessageSquare),
    ("ui-portal", NavIcon::Layers),
    ("ui-tooltip", NavIcon::Info),
    // Navigation & Menus (12)
    ("ui-breadcrumb", NavIcon::MoreHorizontal),
    ("ui-dropdown-menu", NavIcon::ChevronDown),
    ("ui-language-switcher", NavIcon::Globe),
    ("ui-menubar", NavIcon::Menu),
    ("ui-mobile-bottom-nav", NavIcon::Compass),
    ("ui-navbar", NavIcon::Menu),
    ("ui-pagination", NavIcon::Hash),
    ("ui-stepper", NavIcon::GitBranch),
    ("ui-switcher", NavIcon::Compass),
    ("ui-table-pagination", NavIcon::MoreHorizontal),
    ("ui-tabs", NavIcon::SquareStack),
    ("ui-toolbar", NavIcon::Wrench),
    ("ui-user-menu", NavIcon::User),
    // Layout & Shell (13)
    ("ui-accordion", NavIcon::SquareStack),
    ("ui-app-shell", NavIcon::Layout),
    ("ui-aspect-ratio", NavIcon::Maximize),
    ("ui-collapsible", NavIcon::ChevronDown),
    ("ui-dock", NavIcon::Compass),
    ("ui-grid-layout", NavIcon::Grid),
    ("ui-page-header", NavIcon::FileText),
    ("ui-resizable", NavIcon::Columns),
    ("ui-scroll-area", NavIcon::Scroll),
    ("ui-separator", NavIcon::Separator),
    ("ui-sidebar-frame", NavIcon::PanelLeft),
    ("ui-status-bar", NavIcon::Activity),
    ("ui-topbar-frame", NavIcon::Layout),
    // Feedback & Status (11)
    ("ui-alert", NavIcon::AlertTriangle),
    ("ui-empty-state", NavIcon::Info),
    ("ui-loading-state", NavIcon::Loader),
    ("ui-meter", NavIcon::Gauge),
    ("ui-notifications", NavIcon::Bell),
    ("ui-progress", NavIcon::Gauge),
    ("ui-sound", NavIcon::Volume2),
    ("ui-spinner", NavIcon::Loader),
    ("ui-theme", NavIcon::Palette),
    ("ui-theme-toggle", NavIcon::Palette),
    ("ui-toast", NavIcon::MessageSquare),
    // Data Display (15)
    ("ui-avatar", NavIcon::User),
    ("ui-code-block", NavIcon::Code),
    ("ui-description-list", NavIcon::Rows),
    ("ui-diff", NavIcon::GitBranch),
    ("ui-drag-and-drop-list", NavIcon::Move),
    ("ui-kbd", NavIcon::Keyboard),
    ("ui-list", NavIcon::Rows),
    ("ui-markdown", NavIcon::Markdown),
    ("ui-marker", NavIcon::Tag),
    ("ui-pricing", NavIcon::Tag),
    ("ui-stat-card", NavIcon::BarChart),
    ("ui-text-view", NavIcon::FileText),
    ("ui-timeline", NavIcon::GitBranch),
    ("ui-tree-view", NavIcon::FolderTree),
    ("ui-virtual-list", NavIcon::Rows),
    // Media & Workspace (13)
    ("ui-attachment", NavIcon::Upload),
    ("ui-audio-player", NavIcon::Volume2),
    ("ui-bubble", NavIcon::MessageSquare),
    ("ui-carousel", NavIcon::SquareStack),
    ("ui-editor", NavIcon::Code),
    ("ui-image", NavIcon::Image),
    ("ui-message", NavIcon::MessageSquare),
    ("ui-message-scroller", NavIcon::Scroll),
    ("ui-pdf-viewer", NavIcon::FileText),
    ("ui-qr-code", NavIcon::QrCode),
    ("ui-questionnaire", NavIcon::ClipboardList),
    ("ui-settings", NavIcon::Settings),
    ("ui-video-player", NavIcon::Play),
];

/// Returns explicit sidebar, mobile sheet, and command-palette icon overrides.
pub const fn nav_icons() -> &'static [(&'static str, NavIcon)] {
    UI_NAV_ICONS
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::nav::ui::ui_nav_items;

    #[test]
    fn every_ui_nav_item_has_explicit_unique_icon_mapping() {
        let mut seen = HashSet::new();
        for &(id, _) in nav_icons() {
            assert!(seen.insert(id), "duplicate nav_icons entry: {id}");
        }

        let missing: Vec<_> =
            ui_nav_items().iter().map(|entry| entry.id).filter(|id| !seen.contains(id)).collect();
        assert!(missing.is_empty(), "UI nav items missing explicit NavIcon: {missing:?}");
    }
}
