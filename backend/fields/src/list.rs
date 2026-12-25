//! What `#[fields(…)]` asks for.

use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::{Ident, Token};

/// One kind of method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Get,
    Copy,
    Set,
    Edit,
    With,
    Take,
    Names,
    New,
    Build,
    Parts,
}

impl Kind {
    fn read(word: &Ident) -> syn::Result<Self> {
        Ok(match word.to_string().as_str() {
            "get" => Self::Get,
            "copy" => Self::Copy,
            "set" => Self::Set,
            "edit" => Self::Edit,
            "with" => Self::With,
            "take" => Self::Take,
            "names" => Self::Names,
            "new" => Self::New,
            "build" => Self::Build,
            "parts" => Self::Parts,
            _ => {
                return Err(syn::Error::new(
                    word.span(),
                    "one of get, copy, set, edit, with, take, names, new, build, parts",
                ))
            }
        })
    }

    /// Whether the word is about the whole struct and takes no fields.
    fn is_whole(self) -> bool {
        matches!(self, Self::New | Self::Build | Self::Parts)
    }
}

/// One entry, such as `set(price, note)`; no fields named means all.
pub(crate) struct Asked {
    kind: Kind,
    word: Ident,
    fields: Vec<Ident>,
}

impl Asked {
    pub(crate) fn kind(&self) -> Kind {
        self.kind
    }

    pub(crate) fn word(&self) -> &Ident {
        &self.word
    }

    pub(crate) fn fields(&self) -> &[Ident] {
        &self.fields
    }

    pub(crate) fn covers(&self, field: &Ident) -> bool {
        self.fields.is_empty() || self.fields.contains(field)
    }
}

impl Parse for Asked {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let word: Ident = input.parse()?;
        let kind = Kind::read(&word)?;
        let mut fields = Vec::new();
        if input.peek(syn::token::Paren) {
            if kind.is_whole() {
                return Err(syn::Error::new(word.span(), "takes no fields"));
            }
            let inner;
            syn::parenthesized!(inner in input);
            fields.extend(Punctuated::<Ident, Token![,]>::parse_terminated(&inner)?);
        }
        Ok(Self { kind, word, fields })
    }
}
