//! For the tests: a document that asks a root field for everything its
//! answer can have, written from the schema's own introspection.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::test_app::TestBox;

pub(super) struct Documents {
    types: BTreeMap<String, Value>,
}

impl Documents {
    pub(super) async fn of(on: &TestBox) -> Documents {
        let held = "kind name ofType { kind name ofType { kind name ofType { kind name } } }";
        let query = format!(
            "{{ __schema {{ types {{ name kind fields {{ name type {{ {held} }} args {{ name type {{ {held} }} }} }} }} }} }}"
        );
        let mut data = on.data(&query, json!({})).await;
        let Value::Array(list) = data["__schema"]["types"].take() else {
            panic!("no types");
        };
        let named = |entry: Value| (entry["name"].as_str().unwrap().to_string(), entry);
        Documents {
            types: list.into_iter().map(named).collect(),
        }
    }

    /// The names of the fields of `Query` or `Mutation`.
    pub(super) fn roots(&self, root: &str) -> Vec<String> {
        let fields = self.types[root]["fields"].as_array().unwrap();
        fields
            .iter()
            .map(|field| field["name"].as_str().unwrap().to_string())
            .collect()
    }

    /// The document for `field`, each argument a variable of its name.
    pub(super) fn whole(&self, field: &str) -> String {
        let (kind, found) = ["Query", "Mutation"]
            .into_iter()
            .find_map(|root| Some((root, self.field(root, field)?)))
            .unwrap_or_else(|| panic!("no field {field}"));
        let list = |each: &dyn Fn(&str, &Value) -> String| {
            let args = found["args"].as_array().unwrap();
            let each: Vec<_> = args
                .iter()
                .map(|arg| each(arg["name"].as_str().unwrap(), &arg["type"]))
                .collect();
            if each.is_empty() {
                String::new()
            } else {
                format!("({})", each.join(", "))
            }
        };
        let taken = list(&|name, held| format!("${name}: {}", Self::spelled(held)));
        let given = list(&|name, _| format!("{name}: ${name}"));
        let kind = kind.to_lowercase();
        let picked = self.selection(&found["type"]);
        format!("{kind}{taken} {{ {field}{given}{picked} }}")
    }

    fn field(&self, root: &str, name: &str) -> Option<&Value> {
        let fields = self.types[root]["fields"].as_array()?;
        fields.iter().find(|field| field["name"] == name)
    }

    fn selection(&self, held: &Value) -> String {
        let mut named = held;
        while !named["ofType"].is_null() {
            named = &named["ofType"];
        }
        if named["kind"] != "OBJECT" {
            return String::new();
        }
        let fields = self.types[named["name"].as_str().unwrap()]["fields"].as_array();
        let picked: Vec<_> = fields
            .unwrap()
            .iter()
            .map(|field| {
                let name = field["name"].as_str().unwrap();
                format!("{name}{}", self.selection(&field["type"]))
            })
            .collect();
        format!(" {{ {} }}", picked.join(" "))
    }

    fn spelled(held: &Value) -> String {
        match held["kind"].as_str() {
            Some("NON_NULL") => format!("{}!", Self::spelled(&held["ofType"])),
            Some("LIST") => format!("[{}]", Self::spelled(&held["ofType"])),
            _ => held["name"].as_str().unwrap().to_string(),
        }
    }
}
