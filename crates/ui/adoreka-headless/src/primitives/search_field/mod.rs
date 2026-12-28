//! Accessible search field primitives with scope selector and suggestion dropdown.

mod components;
mod context;
mod dropdown;

pub use components::{
    Clear, ClearProps, Control, ControlProps, Input, InputProps, Root, RootProps, Scope,
    ScopeCombobox, ScopeComboboxProps, ScopeProps, Shortcut, ShortcutProps, Spinner, SpinnerProps,
};
pub use context::{FilterPosition, IconPosition, ScopeStyle};
pub use dropdown::{
    Dropdown, DropdownProps, Empty, EmptyProps, Group, GroupLabel, GroupLabelProps, GroupProps,
    OptionItem as Option, OptionItem, OptionProps,
};
