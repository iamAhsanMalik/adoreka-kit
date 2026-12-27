//! Parsing and code generation for the [`crate::attributes!`] macro.

use dioxus_rsx::{Attribute, ElementName};
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, Token, braced};

/// Parsed list of RSX attributes and spread expressions.
pub(crate) struct AttributeList {
    /// Regular key/value, shorthand, or event-handler attributes.
    pub(crate) attributes: Vec<Attribute>,
    /// Spread expressions such as `..existing_attrs`.
    pub(crate) spreads: Vec<SpreadExpr>,
}

/// A spread expression (`..expr`) included in [`AttributeList`].
pub(crate) struct SpreadExpr {
    /// Expression yielding an iterator of attributes.
    pub(crate) expr: Expr,
}

impl Parse for AttributeList {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let element_name: ElementName = if input.peek(Ident) {
            ElementName::Ident(input.parse()?)
        } else {
            return Err(input.error("expected element name (e.g., div, input, button)"));
        };

        let content;
        braced!(content in input);

        let mut attributes = Vec::new();
        let mut spreads = Vec::new();

        while !content.is_empty() {
            if content.peek(Token![..]) {
                let _dots = content.parse::<Token![..]>()?;
                let expr = content.parse::<Expr>()?;
                if !content.is_empty() {
                    let _ = content.parse::<Token![,]>()?;
                }
                spreads.push(SpreadExpr { expr });
                continue;
            }

            let mut attr: Attribute = content.parse()?;
            attr.el_name = Some(element_name.clone());
            attributes.push(attr);
        }

        Ok(Self { attributes, spreads })
    }
}

impl ToTokens for AttributeList {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let attr_tokens: Vec<TokenStream2> = self
            .attributes
            .iter()
            .map(|attr| {
                let rendered = attr.rendered_as_dynamic_attr();
                quote! {
                    let __rendered: Box<[dioxus_vdom::Attribute]> = #rendered;
                    __attrs.extend(__rendered.into_vec());
                }
            })
            .collect();

        let spread_tokens: Vec<TokenStream2> = self
            .spreads
            .iter()
            .map(|spread| {
                let expr = &spread.expr;
                quote! {
                    __attrs.extend(#expr);
                }
            })
            .collect();

        let capacity = self.attributes.len() + self.spreads.len();
        tokens.extend(quote! {
            {
                let mut __attrs: Vec<_> = Vec::with_capacity(#capacity);
                #( #attr_tokens )*
                #( #spread_tokens )*
                __attrs
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_element_name() {
        assert!(syn::parse_str::<AttributeList>("{ class: \"test\" }").is_err());
    }
}
