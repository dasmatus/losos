//! The struct a derive stands on, read and checked.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Error, Fields, Generics, Ident, Index, Member, Token, Visibility};

use crate::field::Field;
use crate::list::{Asked, Kind};

pub(crate) struct Structure {
    vis: Visibility,
    name: Ident,
    generics: Generics,
    fields: Vec<Field>,
    asked: Vec<Asked>,
}

impl Structure {
    pub(crate) fn read(input: &DeriveInput) -> syn::Result<Self> {
        let Data::Struct(data) = &input.data else {
            return Err(Error::new(input.ident.span(), "only a struct has fields"));
        };
        let mut asked = Vec::new();
        for attr in input
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("fields"))
        {
            asked.extend(attr.parse_args_with(Punctuated::<Asked, Token![,]>::parse_terminated)?);
        }
        let structure = Self {
            vis: input.vis.clone(),
            name: input.ident.clone(),
            generics: input.generics.clone(),
            fields: Self::name_fields(&data.fields, &asked)?,
            asked,
        };
        structure.check()?;
        Ok(structure)
    }

    /// A tuple struct's fields take the names in `names(…)`.
    fn name_fields(fields: &Fields, asked: &[Asked]) -> syn::Result<Vec<Field>> {
        let names = asked.iter().find(|entry| entry.kind() == Kind::Names);
        let given = names.map_or(&[][..], Asked::fields);
        if let (Some(entry), Fields::Unnamed(_)) = (names, fields) {
            if given.len() != fields.len() {
                return Err(Error::new(entry.word().span(), "one name for each field"));
            }
        }
        Ok(fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                if let Some(name) = &field.ident {
                    return Field::new(name.clone(), Member::Named(name.clone()), field);
                }
                let name = given.get(index).cloned();
                let name = name.unwrap_or_else(|| format_ident!("value{index}"));
                Field::new(name, Member::Unnamed(Index::from(index)), field)
            })
            .collect())
    }

    /// Every field an entry names is one of the struct's.
    fn check(&self) -> syn::Result<()> {
        let named = self.asked.iter().flat_map(Asked::fields);
        for name in named {
            if !self.fields.iter().any(|field| field.name() == name) {
                return Err(Error::new(name.span(), "no field of this name"));
            }
        }
        Ok(())
    }

    pub(crate) fn vis(&self) -> &Visibility {
        &self.vis
    }

    pub(crate) fn name(&self) -> &Ident {
        &self.name
    }

    pub(crate) fn generics(&self) -> &Generics {
        &self.generics
    }

    pub(crate) fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub(crate) fn expand(&self) -> TokenStream {
        let mut methods = TokenStream::new();
        let mut beside = TokenStream::new();
        for entry in &self.asked {
            match entry.kind() {
                Kind::Names => {}
                Kind::New => methods.extend(self.new_method()),
                Kind::Parts => methods.extend(self.parts_method()),
                Kind::Build => {
                    methods.extend(self.build_method());
                    beside.extend(self.builder());
                }
                kind => {
                    let covered = self
                        .fields
                        .iter()
                        .filter(|field| entry.covers(field.name()));
                    methods.extend(covered.map(|field| self.accessor(kind, field)));
                }
            }
        }
        let name = &self.name;
        let (generics, types, bounds) = self.generics.split_for_impl();
        quote! {
            #[automatically_derived]
            impl #generics #name #types #bounds { #methods }
            #beside
        }
    }
}
