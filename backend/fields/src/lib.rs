//! `#[derive(Fields)]` writes the methods other code reaches a struct's
//! private fields through. `#[fields(…)]` names each method the struct has,
//! so an unused one shows up as dead code and a missing `set` says that
//! nothing outside changes that field. `backend/fields/README.md` lists them.

mod accessors;
mod builder;
mod field;
mod list;
mod structure;

use proc_macro::TokenStream;

/// Getters, setters and a builder for a struct, as its `#[fields(…)]` asks.
#[proc_macro_derive(Fields, attributes(fields))]
pub fn derive_fields(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    structure::Structure::read(&input)
        .map_or_else(syn::Error::into_compile_error, |structure| {
            structure.expand()
        })
        .into()
}
