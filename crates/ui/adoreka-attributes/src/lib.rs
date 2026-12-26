//! Proc macro for creating dynamic attribute lists in Dioxus `0.8`.
//!
//! Provides the [`attributes!`] macro returning a `Vec<dioxus_vdom::Attribute>` suitable for
//! element spread syntax (`..attrs`).

#![forbid(unsafe_code)]

mod attribute_list;

use attribute_list::AttributeList;
use proc_macro::TokenStream;
use quote::ToTokens;

/// Creates a `Vec<Attribute>` from RSX attribute syntax for element spreading.
///
/// Requires an element name followed by braced attributes so namespace and volatility lookup
/// match RSX compilation rules. Supports standard attributes, custom `"data-*"` attributes,
/// event handlers, shorthand variables, and `..existing_attrs` spreads.
#[proc_macro]
pub fn attributes(tokens: TokenStream) -> TokenStream {
    match syn::parse::<AttributeList>(tokens) {
        Ok(list) => list.into_token_stream().into(),
        Err(err) => err.to_compile_error().into(),
    }
}
