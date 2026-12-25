//! What an attribute says: test code, or a lint silenced (rule 4).

use syn::punctuated::Punctuated;
use syn::{Attribute, Meta, Token};

/// Questions asked of one attribute list.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Attributes<'a>(&'a [Attribute]);

impl Attributes<'_> {
    /// `#[cfg(test)]`, so the item is compiled for tests only.
    pub(crate) fn is_cfg_test(&self) -> bool {
        self.0.iter().any(|attr| {
            attr.path().is_ident("cfg")
                && attr
                    .parse_args::<syn::Ident>()
                    .is_ok_and(|ident| ident == "test")
        })
    }

    /// A test function: `#[test]`, `#[tokio::test]`, `#[wasm_bindgen_test]`,
    /// `#[rstest]`, `#[test_case(..)]` and the like.
    pub(crate) fn is_test_function(&self) -> bool {
        self.0.iter().any(|attr| {
            attr.path().segments.last().is_some_and(|segment| {
                let name = segment.ident.to_string();
                name == "test"
                    || name == "rstest"
                    || name.ends_with("_test")
                    || name.starts_with("test_")
            })
        })
    }

    /// A procedural macro's entry point (`#[proc_macro]`, `_derive`,
    /// `_attribute`), which the compiler wants as a free function.
    pub(crate) fn is_proc_macro(&self) -> bool {
        self.0.iter().any(|attr| {
            attr.path()
                .get_ident()
                .is_some_and(|ident| ident.to_string().starts_with("proc_macro"))
        })
    }

    /// `#[path = "..."]` on a module declaration.
    pub(crate) fn path(&self) -> Option<String> {
        self.0.iter().find_map(|attr| match &attr.meta {
            Meta::NameValue(pair) if pair.path.is_ident("path") => match &pair.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(text),
                    ..
                }) => Some(text.value()),
                _ => None,
            },
            _ => None,
        })
    }
}

/// Rule 4: an attribute that silences a lint, and its name.
pub(crate) struct Silencer;

impl Silencer {
    fn is_silencing(path: &syn::Path) -> bool {
        path.is_ident("allow") || path.is_ident("expect")
    }

    /// `allow`, `expect`, or a `cfg_attr` that applies either.
    pub(crate) fn name(attr: &Attribute) -> Option<&'static str> {
        let path = attr.path();
        if Self::is_silencing(path) {
            return Some(if path.is_ident("allow") {
                "allow"
            } else {
                "expect"
            });
        }
        if !path.is_ident("cfg_attr") {
            return None;
        }
        let parts = attr
            .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
            .ok()?;
        parts
            .iter()
            .skip(1)
            .any(|meta| Self::is_silencing(meta.path()))
            .then_some("cfg_attr(.., allow)")
    }
}
