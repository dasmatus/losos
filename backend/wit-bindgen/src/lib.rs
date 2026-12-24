//! `wit_bindgen::generate!` for the plugin crates. Errors implement `core`'s
//! trait, so the crate holding the bindings can be `no_std` (it needs `extern
//! crate alloc`). A lifted list or string is rebuilt through a boxed slice, as
//! `Vec::from_raw_parts(ptr, len, len)` trips clippy's pedantic
//! `same_length_and_capacity`. The rest is wit-bindgen's own.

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
