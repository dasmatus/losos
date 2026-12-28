//! The methods about one field, `new` and `into_parts`.

use proc_macro2::TokenStream;
use quote::quote;

use crate::field::Field;
use crate::list::Kind;
use crate::structure::Structure;

impl Structure {
    pub(crate) fn accessor(&self, kind: Kind, field: &Field) -> TokenStream {
        let vis = self.vis();
        let (member, ty) = (field.member(), field.ty());
        match kind {
            Kind::Get if !field.is_plain() => {
                let (docs, name) = (field.docs(), field.name());
                quote!(#docs #[must_use] #vis const fn #name(&self) -> &#ty { &self.#member })
            }
            Kind::Get | Kind::Copy => {
                let (docs, name) = (field.docs(), field.name());
                quote!(#docs #[must_use] #vis const fn #name(&self) -> #ty { self.#member })
            }
            Kind::Set => {
                let name = field.method("set_", "");
                quote!(#vis fn #name(&mut self, value: #ty) { self.#member = value; })
            }
            Kind::Edit => {
                let name = field.method("", "_mut");
                quote!(#vis const fn #name(&mut self) -> &mut #ty { &mut self.#member })
            }
            Kind::With => {
                let name = field.method("with_", "");
                quote! {
                    #[must_use]
                    #vis fn #name(mut self, value: #ty) -> Self { self.#member = value; self }
                }
            }
            Kind::Take => {
                let name = field.method("into_", "");
                quote!(#[must_use] #vis fn #name(self) -> #ty { self.#member })
            }
            Kind::Names | Kind::New | Kind::Build | Kind::Parts => TokenStream::new(),
        }
    }

    /// `new`, with the fields in the order they are written.
    pub(crate) fn new_method(&self) -> TokenStream {
        let vis = self.vis();
        let names = self.fields().iter().map(Field::name);
        let given = self.fields().iter().map(Field::given);
        let types = self.fields().iter().map(Field::ty);
        quote! {
            #[must_use]
            #vis const fn new(#(#names: #types),*) -> Self { Self { #(#given),* } }
        }
    }

    /// `into_parts`: every field by value, in the order they are written.
    pub(crate) fn parts_method(&self) -> TokenStream {
        let vis = self.vis();
        let members = self.fields().iter().map(Field::member);
        let types = self.fields().iter().map(Field::ty);
        quote! {
            #[must_use]
            #vis fn into_parts(self) -> (#(#types,)*) { (#(self.#members,)*) }
        }
    }
}
