//! `wit_bindgen::generate!` for the plugin crates, with one change to the
//! code it writes: a lifted list or string is rebuilt through a boxed slice
//! instead of `Vec::from_raw_parts(ptr, len, len)`, which clippy's pedantic
//! `same_length_and_capacity` refuses. Everything else is wit-bindgen's own.

mod config;
mod lift;

use proc_macro::TokenStream;

/// Bindings for one WIT world. Takes the fields of wit-bindgen's `generate!`
/// these crates use: `world`, `path`, `pub_export_macro`,
/// `export_macro_name`, `default_bindings_module` and `generate_all`.
#[proc_macro]
pub fn generate(input: TokenStream) -> TokenStream {
    let config = syn::parse_macro_input!(input as config::Config);
    config
        .expand()
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
