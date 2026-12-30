//! The people as the gateway's page lists them: its own, and the ones only
//! some boxes have. A box says who is on it with `GET /api/people/managed`.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_people_core::group::Group;
use losos_people_core::shared::SharedPerson;
use serde_json::{json, Value};

use super::Roster;

impl Roster {
    /// The parts of the boxes in `docs` that can be handed out.
    #[must_use]
    pub fn sections(docs: &BTreeMap<String, Value>) -> BTreeSet<String> {
        docs.values()
            .filter_map(|doc| doc["sections"].as_array())
            .flatten()
            .filter_map(|name| name.as_str().map(ToString::to_string))
            .collect()
    }

    /// The whole page; `docs` is what each box last answered.
    #[must_use]
    pub fn page(&self, docs: &BTreeMap<String, Value>) -> Value {
        let people = self.set().people();
        let people: Vec<Value> = people
            .iter()
            .map(|(name, person)| Self::row(name, person, docs))
            .collect();
        let roles = self.set().roles().roles().iter();
        let role = |(id, role): (&String, &losos_people_core::role_groups::Preset)| json!({ "id": id, "name": role.name(), "sections": role.sections() });
        let sign_in = self.set().rules();
        json!({
            "sections": Self::sections(docs),
            "roles": roles.map(role).collect::<Vec<Value>>(),
            "rules": {
                "twoFactor": sign_in.two_factor(),
                "passwordDays": sign_in.password_days(),
                "passwords": sign_in.passwords(),
            },
            "people": people,
            "elsewhere": self.elsewhere(docs),
        })
    }

    /// One of the gateway's people. The hash stays here.
    fn row(name: &str, person: &SharedPerson, docs: &BTreeMap<String, Value>) -> Value {
        let on: Vec<(&String, &Value)> = Self::accounts(name, docs).collect();
        let owns = |(id, held): &(&String, &Value)| Self::owned(held).then(|| (*id).clone());
        json!({
            "name": name,
            "displayName": person.display_name(),
            "groups": person.groups(),
            "suspended": person.suspended(),
            "twoFactor": on.iter().any(|(_, held)| held["twoFactor"] == true),
            "owns": on.iter().filter_map(owns).collect::<Vec<String>>(),
        })
    }

    /// The accounts called `name`, by box.
    fn accounts<'a>(
        name: &'a str,
        docs: &'a BTreeMap<String, Value>,
    ) -> impl Iterator<Item = (&'a String, &'a Value)> {
        docs.iter().filter_map(move |(id, doc)| {
            let people = doc["people"].as_array()?;
            let held = people.iter().find(|held| held["name"] == name)?;
            Some((id, held))
        })
    }

    fn owned(held: &Value) -> bool {
        let groups = held["groups"].as_array();
        groups.is_some_and(|groups| groups.iter().any(|group| *group == Group::Owner.name()))
    }

    /// The accounts the gateway did not make, by box.
    fn elsewhere(&self, docs: &BTreeMap<String, Value>) -> Vec<Value> {
        let mut found = Vec::new();
        for (id, doc) in docs {
            for held in doc["people"].as_array().into_iter().flatten() {
                let name = held["name"].as_str().unwrap_or_default();
                if !self.set().people().contains_key(name) {
                    found.push(json!({
                        "box": id,
                        "name": name,
                        "displayName": held["displayName"],
                        "owner": Self::owned(held),
                    }));
                }
            }
        }
        found
    }

    /// The groups of an account of one box, without what only that box
    /// gives: the owner's place and the marks.
    #[must_use]
    pub fn portable(held: &Value) -> Vec<String> {
        let groups = held["groups"].as_array().into_iter().flatten();
        groups
            .filter_map(Value::as_str)
            .filter(|group| *group != Group::Owner.name() && !Group::is_mark(group))
            .map(ToString::to_string)
            .collect()
    }
}
