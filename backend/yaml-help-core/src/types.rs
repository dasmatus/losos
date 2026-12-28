//! What a value may be, as `api/*.json` writes it: `text | text[]`,
//! `{Job}`, `"auto" | number` or `&jobs[]`.

use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Type {
    Any,
    Text,
    Number,
    Truth,
    /// This very word.
    Literal(String),
    /// One the file's API lists: a mapping, or words to choose from.
    Named(String),
    /// A mapping whose keys the file names itself.
    Own(Box<Type>),
    List(Box<Type>),
    /// A key the file has under this one at its top.
    Reference(String),
    /// What the step's `uses` takes.
    With,
}

impl Type {
    /// Every kind a value may be.
    pub(crate) fn read(says: &str) -> Vec<Type> {
        says.split(" | ").map(Type::one).collect()
    }

    fn one(says: &str) -> Type {
        if let Some(item) = says.strip_suffix("[]") {
            return Type::List(Box::new(Type::one(item)));
        }
        let inside = |open: char, close: char| says.strip_prefix(open)?.strip_suffix(close);
        if let Some(item) = inside('{', '}') {
            return Type::Own(Box::new(Type::one(item)));
        }
        if let Some(word) = inside('"', '"') {
            return Type::Literal(word.to_string());
        }
        if let Some(place) = says.strip_prefix('&') {
            return Type::Reference(place.to_string());
        }
        match says {
            "any" => Type::Any,
            "text" => Type::Text,
            "number" => Type::Number,
            "boolean" => Type::Truth,
            "@with" => Type::With,
            name => Type::Named(name.to_string()),
        }
    }
}
