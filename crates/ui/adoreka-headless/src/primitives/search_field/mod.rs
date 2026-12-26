//! Accessible search field primitives with scope selector and suggestion dropdown.

mod components;
mod context;

pub use components::{
    Clear, ClearProps, Control, ControlProps, Dropdown, DropdownProps, Empty, EmptyProps, Group,
    GroupLabel, GroupLabelProps, GroupProps, Input, InputProps, OptionItem as Option, OptionItem,
    OptionProps, Root, RootProps, Scope, ScopeCombobox, ScopeComboboxProps, ScopeProps, Shortcut,
    ShortcutProps, Spinner, SpinnerProps,
};
pub use context::{FilterPosition, IconPosition, ScopeStyle};
