//! pm's plugin world for Mesh CI's pm plugin (`losos-pm-ci`), generated
//! from `../pm-ci/wit/plugin.wit`. The export glue wit-bindgen writes
//! lives in the `export!` macro, so the plugin itself holds no `unsafe`.
#![no_std]

extern crate alloc;

#[doc(hidden)]
pub mod bindings {
    losos_wit_bindgen::generate!({
        world: "container-plugin",
        path: "../pm-ci/wit",
        pub_export_macro: true,
        export_macro_name: "export",
        default_bindings_module: "losos_pm_ci_wit::bindings",
    });
}

pub use bindings::*;
