//! What a value is, as `api/*.json` writes it: `string`, `UptimeDay[]`,
//! `Promise<Response>`, `"a" | "b"` or `(name: Reading) => void`.

use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};

mod parse;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Anything, or not known.
    Any,
    Text,
    Number,
    Truth,
    /// One of these texts.
    Choice(Vec<String>),
    List(Box<Kind>),
    Pair(Vec<Kind>),
    Promise(Box<Kind>),
    Function(Box<Signature>),
    /// One of the API's own.
    Named(String),
    /// One the text writes itself.
    Object(Vec<(String, Kind)>),
    /// What the argument of this name is, or the reading it names.
    Argument(String),
}

/// What a function takes and gives.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Signature {
    takes: Vec<Takes>,
    gives: Kind,
    /// What it gives, as written.
    says: String,
}

/// One argument.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub(crate) struct Takes {
    name: String,
    needed: bool,
    kind: Kind,
    /// With its name and kind, as written.
    says: String,
}

impl Kind {
    /// What is left when `known` says what a name stands for.
    pub(crate) fn with(self, known: &dyn Fn(&Kind) -> Option<Kind>) -> Kind {
        if let Some(kind) = known(&self) {
            return kind;
        }
        let each = |kinds: Vec<Kind>| kinds.into_iter().map(|kind| kind.with(known)).collect();
        match self {
            Kind::List(kind) => Kind::List(Box::new(kind.with(known))),
            Kind::Promise(kind) => Kind::Promise(Box::new(kind.with(known))),
            Kind::Pair(kinds) => Kind::Pair(each(kinds)),
            Kind::Function(signature) => {
                let Signature { takes, gives, says } = *signature;
                let takes = takes.into_iter().map(|one| Takes {
                    kind: one.kind.with(known),
                    ..one
                });
                Kind::Function(Box::new(Signature {
                    takes: takes.collect(),
                    gives: gives.with(known),
                    says,
                }))
            }
            other => other,
        }
    }

    /// The name of a kind, for the script's own values.
    pub(crate) fn says(&self) -> String {
        match self {
            Kind::Any | Kind::Argument(_) => "any".to_string(),
            Kind::Text | Kind::Choice(_) => "string".to_string(),
            Kind::Number => "number".to_string(),
            Kind::Truth => "boolean".to_string(),
            Kind::List(kind) => kind.says() + "[]",
            Kind::Pair(kinds) => {
                let kinds: Vec<String> = kinds.iter().map(Kind::says).collect();
                alloc::format!("[{}]", kinds.join(", "))
            }
            Kind::Promise(kind) => alloc::format!("Promise<{}>", kind.says()),
            Kind::Function(signature) => {
                let takes = signature.takes.iter().map(|takes| takes.says.as_str());
                let takes: Vec<&str> = takes.collect();
                alloc::format!("({}) => {}", takes.join(", "), signature.says)
            }
            Kind::Named(name) => name.clone(),
            Kind::Object(fields) => {
                let names = fields.iter().map(|(name, _)| name.as_str());
                let names: Vec<&str> = names.collect();
                alloc::format!("{{ {} }}", names.join(", "))
            }
        }
    }
}
