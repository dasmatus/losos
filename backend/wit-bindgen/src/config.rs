//! The macro's input, and the bindings wit-bindgen writes for it.

use std::path::PathBuf;

use proc_macro2::{Span, TokenStream};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{braced, Ident, LitBool, LitStr, Token};
use wit_bindgen_core::wit_parser::Resolve;
use wit_bindgen_core::{Files, WorldGenerator};
use wit_bindgen_rust::Opts;

use crate::lift::Lift;

/// One `field: value` (or a bare `field`, read as `true`).
struct Field {
    name: Ident,
    text: Option<LitStr>,
    switch: Option<LitBool>,
}

impl Parse for Field {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name: Ident = input.parse()?;
        let mut field = Field {
            name,
            text: None,
            switch: None,
        };
        if input.parse::<Option<Token![:]>>()?.is_some() {
            if input.peek(LitStr) {
                field.text = Some(input.parse()?);
            } else {
                field.switch = Some(input.parse()?);
            }
        }
        Ok(field)
    }
}

impl Field {
    fn text(&self) -> syn::Result<String> {
        self.text
            .as_ref()
            .map(LitStr::value)
            .ok_or_else(|| syn::Error::new(self.name.span(), "expected a string"))
    }

    fn switch(&self) -> bool {
        self.switch.as_ref().is_none_or(LitBool::value)
    }
}

/// What to generate: wit-bindgen's options, the world and its WIT folder.
pub(crate) struct Config {
    opts: Opts,
    world: Option<String>,
    path: PathBuf,
}

impl Parse for Config {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let content;
        braced!(content in input);
        let fields = Punctuated::<Field, Token![,]>::parse_terminated(&content)?;
        let mut config = Config {
            opts: Opts::default(),
            world: None,
            path: PathBuf::from("wit"),
        };
        for field in fields {
            config.take(&field)?;
        }
        Ok(config)
    }
}

impl Config {
    fn take(&mut self, field: &Field) -> syn::Result<()> {
        match field.name.to_string().as_str() {
            "world" => self.world = Some(field.text()?),
            "path" => self.path = PathBuf::from(field.text()?),
            "pub_export_macro" => self.opts.pub_export_macro = field.switch(),
            "export_macro_name" => self.opts.export_macro_name = Some(field.text()?),
            "default_bindings_module" => {
                self.opts.default_bindings_module = Some(field.text()?);
            }
            "generate_all" => self.opts.generate_all = field.switch(),
            other => {
                let message = format!("unknown field `{other}`");
                return Err(syn::Error::new(field.name.span(), message));
            }
        }
        Ok(())
    }

    fn failed(error: impl std::fmt::Display) -> syn::Error {
        syn::Error::new(Span::call_site(), error.to_string())
    }

    /// wit-bindgen's bindings with the lifts rewritten, plus an
    /// `include_bytes!` per WIT file so a change to one rebuilds the crate.
    pub(crate) fn expand(self) -> syn::Result<TokenStream> {
        let root = std::env::var("CARGO_MANIFEST_DIR").map_err(Self::failed)?;
        let folder = PathBuf::from(root).join(&self.path);
        let folder = folder.canonicalize().unwrap_or(folder);
        let mut resolve = Resolve::default();
        let (package, sources) = resolve.push_path(folder).map_err(Self::failed)?;
        let world = resolve
            .select_world(&[package], self.world.as_deref())
            .map_err(Self::failed)?;
        let mut files = Files::default();
        self.opts
            .build()
            .generate(&mut resolve, world, &mut files)
            .map_err(Self::failed)?;
        let (_, bytes) = files
            .iter()
            .next()
            .ok_or_else(|| Self::failed("no output"))?;
        let source = std::str::from_utf8(bytes).map_err(Self::failed)?;
        let mut tokens: TokenStream = Lift::new(source)
            .rewritten()
            .parse()
            .map_err(Self::failed)?;
        for file in sources.paths() {
            let include = format!(
                "const _: &[u8] = include_bytes!({:?});",
                file.display().to_string()
            );
            tokens.extend(include.parse::<TokenStream>().map_err(Self::failed)?);
        }
        Ok(tokens)
    }
}
