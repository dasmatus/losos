//! What may stand where in a file: `api/*.json`. A key there may end in a
//! mark: `!` for one that must be there, `~` for one the box takes and does
//! nothing with, or that is only for old files, and `^` for one it refuses.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde_json::{Map, Value};

use crate::{entry::Step, kind::Kind, types::Type};

/// What the box does with a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Optional,
    Required,
    /// Allowed, and not suggested.
    Quiet,
    Refused,
}

/// A key of a mapping.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, says, about), copy(mark))]
pub(crate) struct Member {
    name: String,
    /// What it takes, as written.
    says: String,
    mark: Mark,
    /// The key of its description.
    about: String,
}

pub(crate) struct Schema {
    kind: Kind,
    api: Map<String, Value>,
}

impl Member {
    fn read(kind: Kind, mapping: &str, (name, says): (&String, &Value)) -> Member {
        let bare = name.trim_end_matches(['!', '~', '^']);
        Member {
            name: bare.to_string(),
            says: says.as_str().unwrap_or("any").to_string(),
            mark: match name.chars().last() {
                Some('!') => Mark::Required,
                Some('~') => Mark::Quiet,
                Some('^') => Mark::Refused,
                _ => Mark::Optional,
            },
            about: format!("yamlHelp.{}.{mapping}.{bare}", kind.name()),
        }
    }

    pub(crate) fn is_offered(&self) -> bool {
        matches!(self.mark, Mark::Optional | Mark::Required) && !self.name.starts_with('*')
    }

    /// As documentation writes it: `needs: jobs | jobs[]`.
    pub(crate) fn shape(&self) -> String {
        match self.says.as_str() {
            "@with" => format!("{}: {{ … }}", self.name),
            // A function.
            says if says.starts_with('(') => format!("{}{says}", self.name),
            says => format!("{}: {}", self.name, says.replace('&', "")),
        }
    }

    /// Whether the name stands for more than itself: `*`, or `*x-` for every
    /// name with that start.
    fn takes(&self, name: &str) -> bool {
        match self.name.strip_prefix('*') {
            Some(start) => name.starts_with(start),
            None => self.name == name,
        }
    }
}

impl Schema {
    pub(crate) fn new(kind: Kind) -> Schema {
        Schema {
            kind,
            api: serde_json::from_str(kind.api()).unwrap_or_default(),
        }
    }

    /// The keys of a mapping, or nothing when the name is no mapping's.
    pub(crate) fn members(&self, mapping: &str) -> Option<Vec<Member>> {
        let members = self.api.get(mapping)?.as_object()?.iter();
        let members = members.map(|member| Member::read(self.kind, mapping, member));
        Some(members.collect())
    }

    /// The key of a mapping that a name is.
    pub(crate) fn member(&self, mapping: &str, name: &str) -> Option<Member> {
        let mut members = self.members(mapping)?.into_iter();
        members.find(|member| member.takes(name))
    }

    /// The words to choose from under a name.
    pub(crate) fn choices(&self, name: &str) -> Option<Vec<String>> {
        let words = self.api.get(name)?.as_array()?.iter();
        let words = words.filter_map(Value::as_str).map(ToString::to_string);
        Some(words.collect())
    }

    /// The key of a choice's description; an action's is without its version.
    pub(crate) fn about(&self, choices: &str, word: &str) -> String {
        let word = word.split('@').next().unwrap_or_default();
        format!("yamlHelp.{}.{choices}.{word}", self.kind.name())
    }

    /// What may stand at a place. `with` says what the step there uses.
    pub(crate) fn at(&self, path: &[Step], with: &dyn Fn(&[Step]) -> Option<String>) -> Vec<Type> {
        let mut types = Vec::from([Type::Named("root".to_string())]);
        for (depth, step) in path.iter().enumerate() {
            let inside = types.iter().flat_map(|one| self.inside(one, step));
            types = inside.collect();
            for one in &mut types {
                if *one == Type::With {
                    let action = with(&path[..depth]).map(|name| format!("with:{name}"));
                    let action = action.filter(|name| self.api.contains_key(name));
                    *one = action.map_or(Type::Any, Type::Named);
                }
            }
        }
        types
    }

    /// What may stand one step into a value of a type.
    fn inside(&self, one: &Type, step: &Step) -> Vec<Type> {
        match (one, step) {
            (Type::Any, _) => Vec::from([Type::Any]),
            (Type::List(item), Step::Item(_)) | (Type::Own(item), Step::Key(_)) => {
                Vec::from([Type::clone(item)])
            }
            (Type::Named(mapping), Step::Key(name)) => {
                let member = self.member(mapping, name);
                member.map_or_default(|member| Type::read(&member.says))
            }
            _ => Vec::new(),
        }
    }

    /// The keys of every description in the file's API.
    pub(crate) fn keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        for name in self.api.keys().filter(|name| !name.starts_with("outputs:")) {
            let members = self.members(name).unwrap_or_default().into_iter();
            let told = members.filter(Member::is_offered);
            keys.extend(told.map(|member| member.about));
            let choices = self.choices(name).unwrap_or_default().into_iter();
            keys.extend(choices.map(|word| self.about(name, &word)));
        }
        keys
    }
}
