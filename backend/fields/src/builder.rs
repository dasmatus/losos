//! The builder: `Order::build().id(…).price(…).done()`. Each field is a type
//! parameter that is `()` until it is given, and `done` exists only once
//! every one has its own type, so a forgotten field does not compile.

use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::{GenericParam, Generics, Ident};

use crate::field::Field;
use crate::structure::Structure;

impl Structure {
    fn builder_name(&self) -> Ident {
        format_ident!("{}Builder", self.name(), span = Span::call_site())
    }

    /// The type parameters that stand for the fields.
    fn slots(&self) -> Vec<Ident> {
        let count = self.fields().len();
        (0..count)
            .map(|index| format_ident!("Field{index}"))
            .collect()
    }

    /// The struct's own parameters as arguments, each with a comma after it.
    fn own_arguments(&self) -> TokenStream {
        let arguments = self.generics().params.iter().map(|param| match param {
            GenericParam::Lifetime(lifetime) => {
                let lifetime = &lifetime.lifetime;
                quote!(#lifetime,)
            }
            GenericParam::Type(ty) => {
                let name = &ty.ident;
                quote!(#name,)
            }
            GenericParam::Const(value) => {
                let name = &value.ident;
                quote!(#name,)
            }
        });
        quote!(#(#arguments)*)
    }

    pub(crate) fn build_method(&self) -> TokenStream {
        let (vis, builder, own) = (self.vis(), self.builder_name(), self.own_arguments());
        let names = self.fields().iter().map(Field::name);
        let empty = self.fields().iter().map(|_| quote!(()));
        quote! {
            /// Starts one; `done` ends it once every field is given.
            #[must_use]
            #vis const fn build() -> #builder<#own #(#empty),*> {
                #builder { #(#names: (),)* of: ::core::marker::PhantomData }
            }
        }
    }

    pub(crate) fn builder(&self) -> TokenStream {
        let (vis, name, builder) = (self.vis(), self.name(), self.builder_name());
        let slots = self.slots();
        let names: Vec<_> = self.fields().iter().map(Field::name).collect();
        let types = self.fields().iter().map(Field::ty);
        let members = self.fields().iter().map(Field::member);
        let own = self.own_arguments();
        let mut open: Generics = self.generics().clone();
        for param in open.type_params_mut() {
            param.default = None;
        }
        open.params.extend(
            slots
                .iter()
                .map(|slot| -> GenericParam { syn::parse_quote!(#slot) }),
        );
        let (open_params, _, bounds) = open.split_for_impl();
        let (generics, own_types, _) = self.generics().split_for_impl();
        let steps = self.steps(&slots, &own);
        let about = format!("A [`{name}`] being put together.");
        quote! {
            #[doc = #about]
            #[must_use]
            #vis struct #builder #open_params #bounds {
                #(#names: #slots,)*
                of: ::core::marker::PhantomData<fn() -> #name #own_types>,
            }

            #[automatically_derived]
            impl #open_params #builder<#own #(#slots),*> #bounds { #steps }

            #[automatically_derived]
            impl #generics #builder<#own #(#types),*> #bounds {
                #[must_use]
                #vis fn done(self) -> #name #own_types {
                    #name { #(#members: self.#names),* }
                }
            }
        }
    }

    /// One method for each field, which fills its slot.
    fn steps(&self, slots: &[Ident], own: &TokenStream) -> TokenStream {
        let (vis, builder) = (self.vis(), self.builder_name());
        let names: Vec<_> = self.fields().iter().map(Field::name).collect();
        let steps = self.fields().iter().enumerate().map(|(index, field)| {
            let (name, ty) = (field.name(), field.ty());
            let after = slots.iter().enumerate().map(|(at, slot)| {
                if at == index {
                    quote!(#ty)
                } else {
                    quote!(#slot)
                }
            });
            let kept = names.iter().enumerate().map(|(at, name)| {
                if at == index {
                    quote!(#name: value)
                } else {
                    quote!(#name: self.#name)
                }
            });
            quote! {
                #vis fn #name(self, value: #ty) -> #builder<#own #(#after),*> {
                    #builder { #(#kept,)* of: ::core::marker::PhantomData }
                }
            }
        });
        quote!(#(#steps)*)
    }
}
