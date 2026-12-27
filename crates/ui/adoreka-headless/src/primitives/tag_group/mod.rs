//! Accessible tag group primitives (`role="grid"`, removable chips).

mod components;
mod context;
mod item;

pub use components::{Label, LabelProps, List, ListProps, Multi, MultiProps, Root, RootProps};
pub use context::TagGroupCtx;
pub use item::{Empty, EmptyProps, Item, ItemProps, RemoveButton, RemoveButtonProps};
