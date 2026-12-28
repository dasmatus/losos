//! Asks LosOS Repos over GraphQL: a field by its name, with everything its
//! type has, which the schema's own files say.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

/// One question: the field and its arguments.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Question<'a> {
    field: &'a str,
    given: Value,
}

/// `Query` or `Mutation`, the field's arguments and its type's name.
struct Root {
    kind: &'static str,
    given: BTreeMap<String, String>,
    is: String,
}

/// What the `.graphql` files declare. They hold one field to a line.
#[derive(Default)]
struct Declared {
    roots: BTreeMap<String, Root>,
    types: BTreeMap<String, Vec<(String, String)>>,
}

impl Question<'_> {
    /// The body to post to `/api/graphql`.
    pub(crate) fn body(&self) -> String {
        let declared = Declared::read();
        let root = declared
            .roots
            .get(self.field)
            .unwrap_or_else(|| panic!("the schema has no field {}", self.field));
        let given = self.given.as_object().unwrap();
        let list = |each: &dyn Fn(&String) -> String| {
            let list: Vec<String> = given.keys().map(each).collect();
            if list.is_empty() {
                String::new()
            } else {
                format!("({})", list.join(", "))
            }
        };
        let taken = list(&|name| format!("${name}: {}", root.given[name]));
        let filled = list(&|name| format!("{name}: ${name}"));
        let field = self.field;
        let picked = declared.picked(&root.is, 0);
        json!({
            "query": format!("{}{taken} {{ {field}{filled}{picked} }}", root.kind),
            "variables": self.given,
        })
        .to_string()
    }

    /// The field's value and 200, or its refusal's status and sentence.
    pub(crate) fn answer(&self, status: u16, text: &str) -> (u16, Value) {
        let mut doc: Value =
            serde_json::from_str(text).unwrap_or_else(|_| panic!("not JSON: {status} {text}"));
        let refused = doc["errors"][0].clone();
        if refused.is_null() {
            assert_eq!(status, 200, "{doc}");
            return (status, doc["data"][self.field].take());
        }
        let own = refused["extensions"]["status"].as_u64();
        let told = own.map_or(status, |own| u16::try_from(own).unwrap());
        assert_ne!(told, 200, "the request itself is wrong: {doc}");
        (told, json!({ "message": refused["message"] }))
    }
}

impl Declared {
    fn read() -> Declared {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/forge/graph/schema");
        let mut declared = Declared::default();
        for file in std::fs::read_dir(folder).unwrap() {
            declared.take(&std::fs::read_to_string(file.unwrap().path()).unwrap());
        }
        declared
    }

    fn take(&mut self, text: &str) {
        let mut inside = String::new();
        for line in text.lines().map(str::trim) {
            if let Some(opened) = line.strip_suffix(" {") {
                inside = opened.to_string();
            } else if line.starts_with(|first: char| first.is_ascii_alphabetic()) {
                self.member(&inside, line);
            }
        }
    }

    fn member(&mut self, inside: &str, line: &str) {
        let kind = match inside {
            "extend type Query" => "query",
            "extend type Mutation" => "mutation",
            _ => {
                let (name, is) = line.split_once(": ").unwrap();
                let name_of = |of: &str| of.rsplit(' ').next().unwrap().to_string();
                let members = self.types.entry(name_of(inside)).or_default();
                members.push((name.to_string(), Self::named(is)));
                return;
            }
        };
        let (field, _) = line.split_once(" @route(").unwrap();
        let (head, is) = field.rsplit_once(": ").unwrap();
        let (name, given) = head.split_once('(').unwrap_or((head, ""));
        let given = given
            .trim_end_matches(')')
            .split(", ")
            .filter_map(|one| one.split_once(": "))
            .map(|(name, is)| (name.to_string(), is.to_string()))
            .collect();
        let is = Self::named(is);
        self.roots
            .insert(name.to_string(), Root { kind, given, is });
    }

    /// The type's bare name: `[Repo!]!` is `Repo`.
    fn named(is: &str) -> String {
        is.replace(['[', ']', '!'], "")
    }

    /// `{ a b { c } }`: all a type has, or nothing for a scalar.
    fn picked(&self, name: &str, deep: usize) -> String {
        let Some(members) = self.types.get(name).filter(|_| deep < 6) else {
            return String::new();
        };
        let each: Vec<String> = members
            .iter()
            .map(|(member, is)| format!("{member}{}", self.picked(is, deep + 1)))
            .collect();
        format!(" {{ {} }}", each.join(" "))
    }
}
