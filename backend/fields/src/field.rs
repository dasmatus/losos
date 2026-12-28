//! One field: its name, how the struct reaches it, and its type.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{GenericArgument, Ident, Member, PathArguments, Type};

pub(crate) struct Field {
    name: Ident,
    member: Member,
    ty: Type,
    docs: Vec<syn::Attribute>,
}

impl Field {
    pub(crate) fn new(name: Ident, member: Member, field: &syn::Field) -> Self {
        let docs = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("doc"));
        Self {
            name,
            member,
            ty: field.ty.clone(),
            docs: docs.cloned().collect(),
        }
    }

    pub(crate) fn name(&self) -> &Ident {
        &self.name
    }

    pub(crate) fn member(&self) -> &Member {
        &self.member
    }

    /// The field in a struct literal, filled from the argument of its name.
    pub(crate) fn given(&self) -> TokenStream {
        let (name, member) = (&self.name, &self.member);
        match member {
            Member::Named(_) => quote!(#name),
            Member::Unnamed(_) => quote!(#member: #name),
        }
    }

    pub(crate) fn ty(&self) -> &Type {
        &self.ty
    }

    /// The field's own doc comment, for its getter.
    pub(crate) fn docs(&self) -> TokenStream {
        let docs = &self.docs;
        quote!(#(#docs)*)
    }

    /// `before` + the name + `after`, without a raw name's `r#`.
    pub(crate) fn method(&self, before: &str, after: &str) -> Ident {
        format_ident!(
            "{before}{}{after}",
            self.name.unraw(),
            span = Span::call_site()
        )
    }

    /// Whether a getter hands the value itself out: a number, a `bool`, a
    /// `char`, a shared reference, or an `Option` of one.
    pub(crate) fn is_plain(&self) -> bool {
        Self::plain(&self.ty)
    }

    fn plain(ty: &Type) -> bool {
        match ty {
            Type::Reference(reference) => reference.mutability.is_none(),
            Type::Path(path) if path.qself.is_none() => {
                let Some(last) = path.path.segments.last() else {
                    return false;
                };
                match &last.arguments {
                    PathArguments::None => Self::is_primitive(&last.ident.to_string()),
                    PathArguments::AngleBracketed(inside) if last.ident == "Option" => {
                        matches!(inside.args.first(), Some(GenericArgument::Type(ty)) if Self::plain(ty))
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    fn is_primitive(name: &str) -> bool {
        matches!(
            name,
            "bool"
                | "char"
                | "f32"
                | "f64"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
        )
    }
}
