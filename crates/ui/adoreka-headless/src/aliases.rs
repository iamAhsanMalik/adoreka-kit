//! `PascalCase` module aliases matching upstream `DioxusLabs/components` conventions.

#[cfg(feature = "core")]
pub use crate::primitives::accordion as Accordion;
#[cfg(feature = "core")]
pub use crate::primitives::alert as Alert;
#[cfg(feature = "core")]
pub use crate::primitives::alert_dialog as AlertDialog;
#[cfg(feature = "enterprise")]
pub use crate::primitives::app_shell as AppShell;
#[cfg(feature = "core")]
pub use crate::primitives::aspect_ratio as AspectRatio;
#[cfg(feature = "enterprise")]
pub use crate::primitives::attachment as Attachment;
#[cfg(feature = "media")]
pub use crate::primitives::audio_player as AudioPlayer;
#[cfg(feature = "core")]
pub use crate::primitives::avatar as Avatar;
#[cfg(feature = "core")]
pub use crate::primitives::badge as Badge;
#[cfg(feature = "core")]
pub use crate::primitives::breadcrumb as Breadcrumb;
#[cfg(feature = "enterprise")]
pub use crate::primitives::bubble as Bubble;
#[cfg(feature = "core")]
pub use crate::primitives::button as Button;
#[cfg(feature = "core")]
pub use crate::primitives::calendar as Calendar;
#[cfg(feature = "core")]
pub use crate::primitives::card as Card;
#[cfg(feature = "media")]
pub use crate::primitives::carousel as Carousel;
#[cfg(feature = "core")]
pub use crate::primitives::checkbox as Checkbox;
#[cfg(feature = "forms")]
pub use crate::primitives::choice_cards as ChoiceCards;
#[cfg(feature = "data")]
pub use crate::primitives::code_block as CodeBlock;
#[cfg(feature = "core")]
pub use crate::primitives::collapsible as Collapsible;
#[cfg(feature = "core")]
pub use crate::primitives::color_picker as ColorPicker;
#[cfg(feature = "core")]
pub use crate::primitives::combobox as Combobox;
#[cfg(feature = "enterprise")]
pub use crate::primitives::command as Command;
#[cfg(feature = "enterprise")]
pub use crate::primitives::command_palette as CommandPalette;
#[cfg(feature = "enterprise")]
pub use crate::primitives::confirm_dialog as ConfirmDialog;
#[cfg(feature = "core")]
pub use crate::primitives::context_menu as ContextMenu;
#[cfg(feature = "data")]
pub use crate::primitives::copy_button as CopyButton;
#[cfg(feature = "core")]
pub use crate::primitives::date_picker as DatePicker;
#[cfg(feature = "data")]
pub use crate::primitives::description_list as DescriptionList;
#[cfg(feature = "core")]
pub use crate::primitives::dialog as Dialog;
#[cfg(feature = "data")]
pub use crate::primitives::diff as Diff;
#[cfg(feature = "enterprise")]
pub use crate::primitives::dock as Dock;
#[cfg(feature = "core")]
pub use crate::primitives::drag_and_drop_list as DragAndDropList;
#[cfg(feature = "core")]
pub use crate::primitives::drawer as Drawer;
#[cfg(feature = "core")]
pub use crate::primitives::dropdown_menu as DropdownMenu;
#[cfg(feature = "core")]
pub use crate::primitives::dropdown_menu as Menu;
#[cfg(feature = "data")]
pub use crate::primitives::editor as Editor;
#[cfg(feature = "core")]
pub use crate::primitives::empty_state as EmptyState;
#[cfg(feature = "core")]
pub use crate::primitives::field as Field;
#[cfg(feature = "core")]
pub use crate::primitives::fieldset as Fieldset;
#[cfg(feature = "forms")]
pub use crate::primitives::file_dropzone as FileDropzone;
#[cfg(feature = "enterprise")]
pub use crate::primitives::filter_toolbar as FilterToolbar;
#[cfg(feature = "forms")]
pub use crate::primitives::form_field as FormField;
#[cfg(feature = "core")]
pub use crate::primitives::grid_layout as GridLayout;
#[cfg(feature = "core")]
pub use crate::primitives::hover_card as HoverCard;
#[cfg(feature = "media")]
pub use crate::primitives::image as Image;
#[cfg(feature = "forms")]
pub use crate::primitives::input as Input;
#[cfg(feature = "core")]
pub use crate::primitives::kbd as Kbd;
#[cfg(feature = "core")]
pub use crate::primitives::label as Label;
#[cfg(feature = "enterprise")]
pub use crate::primitives::language_switcher as LanguageSwitcher;
#[cfg(feature = "data")]
pub use crate::primitives::list as List;
#[cfg(feature = "core")]
pub use crate::primitives::listbox as Listbox;
#[cfg(feature = "core")]
pub use crate::primitives::loading_state as LoadingState;
#[cfg(feature = "data")]
pub use crate::primitives::markdown as Markdown;
#[cfg(feature = "core")]
pub use crate::primitives::marker as Marker;
#[cfg(feature = "media")]
pub use crate::primitives::media_lightbox as MediaLightbox;
#[cfg(feature = "core")]
pub use crate::primitives::menubar as Menubar;
#[cfg(feature = "enterprise")]
pub use crate::primitives::message as Message;
#[cfg(feature = "enterprise")]
pub use crate::primitives::message_scroller as MessageScroller;
#[cfg(feature = "data")]
pub use crate::primitives::meter as Meter;
#[cfg(feature = "enterprise")]
pub use crate::primitives::mobile_bottom_nav as MobileBottomNav;
#[cfg(feature = "core")]
pub use crate::primitives::navbar as Navbar;
#[cfg(feature = "enterprise")]
pub use crate::primitives::notifications as Notifications;
#[cfg(feature = "forms")]
pub use crate::primitives::number_field as NumberField;
#[cfg(feature = "forms")]
pub use crate::primitives::otp_input as OtpInput;
#[cfg(feature = "enterprise")]
pub use crate::primitives::page_header as PageHeader;
#[cfg(feature = "core")]
pub use crate::primitives::pagination as Pagination;
#[cfg(feature = "forms")]
pub use crate::primitives::password_input as PasswordInput;
#[cfg(feature = "media")]
pub use crate::primitives::pdf_viewer as PdfViewer;
#[cfg(feature = "core")]
pub use crate::primitives::popover as Popover;
#[cfg(feature = "core")]
pub use crate::primitives::portal as Portal;
#[cfg(feature = "enterprise")]
pub use crate::primitives::pricing as Pricing;
#[cfg(feature = "core")]
pub use crate::primitives::progress as Progress;
#[cfg(feature = "data")]
pub use crate::primitives::qr_code as QrCode;
#[cfg(feature = "forms")]
pub use crate::primitives::questionnaire as Questionnaire;
#[cfg(feature = "core")]
pub use crate::primitives::radio_group as RadioGroup;
#[cfg(feature = "forms")]
pub use crate::primitives::rating as Rating;
#[cfg(feature = "enterprise")]
pub use crate::primitives::resizable as Resizable;
#[cfg(feature = "core")]
pub use crate::primitives::scroll_area as ScrollArea;
#[cfg(feature = "forms")]
pub use crate::primitives::search_field as SearchField;
#[cfg(feature = "core")]
pub use crate::primitives::select as Select;
#[cfg(feature = "core")]
pub use crate::primitives::separator as Separator;
#[cfg(feature = "enterprise")]
pub use crate::primitives::settings as Settings;
#[cfg(feature = "enterprise")]
pub use crate::primitives::sidebar_frame as SidebarFrame;
#[cfg(feature = "core")]
pub use crate::primitives::slider as Slider;
#[cfg(feature = "sound")]
pub use crate::primitives::sound as Sound;
#[cfg(feature = "core")]
pub use crate::primitives::spinner as Spinner;
#[cfg(feature = "enterprise")]
pub use crate::primitives::split_button as SplitButton;
#[cfg(feature = "data")]
pub use crate::primitives::stat_card as StatCard;
#[cfg(feature = "enterprise")]
pub use crate::primitives::status_bar as StatusBar;
#[cfg(feature = "enterprise")]
pub use crate::primitives::stepper as Stepper;
#[cfg(feature = "core")]
pub use crate::primitives::switch as Switch;
#[cfg(feature = "enterprise")]
pub use crate::primitives::switcher as Switcher;
#[cfg(feature = "enterprise")]
pub use crate::primitives::table_pagination as TablePagination;
#[cfg(feature = "core")]
pub use crate::primitives::tabs as Tabs;
#[cfg(feature = "core")]
pub use crate::primitives::tag_group as TagGroup;
#[cfg(feature = "forms")]
pub use crate::primitives::tag_input as TagInput;
#[cfg(feature = "data")]
pub use crate::primitives::text_view as TextView;
#[cfg(feature = "core")]
pub use crate::primitives::theme as Theme;
#[cfg(feature = "core")]
pub use crate::primitives::theme_toggle as ThemeToggle;
#[cfg(feature = "forms")]
pub use crate::primitives::time_field as TimeField;
#[cfg(feature = "data")]
pub use crate::primitives::timeline as Timeline;
#[cfg(feature = "core")]
pub use crate::primitives::toast as Toast;
#[cfg(feature = "core")]
pub use crate::primitives::toggle as Toggle;
#[cfg(feature = "core")]
pub use crate::primitives::toggle_group as ToggleGroup;
#[cfg(feature = "core")]
pub use crate::primitives::toolbar as Toolbar;
#[cfg(feature = "core")]
pub use crate::primitives::tooltip as Tooltip;
#[cfg(feature = "enterprise")]
pub use crate::primitives::topbar_frame as TopbarFrame;
#[cfg(feature = "data")]
pub use crate::primitives::tree_view as TreeView;
#[cfg(feature = "enterprise")]
pub use crate::primitives::user_menu as UserMenu;
#[cfg(feature = "media")]
pub use crate::primitives::video_player as VideoPlayer;
#[cfg(feature = "core")]
pub use crate::primitives::virtual_list as VirtualList;
