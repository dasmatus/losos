//! The one set of settings an edge gateway keeps for its boxes, and what a
//! box still has to take over from it. No network here: `keeper` asks the
//! boxes.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Option names with a Nix literal each, or `None` for the default.
type Values = BTreeMap<String, Option<String>>;

/// How long one literal may be.
enum Limit {
    LiteralBytes = 4096,
}

/// What the gateway decided. An option in neither map is left as each box
/// has it, so a box that joins changes nothing nobody set here.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Settings {
    /// For every box.
    #[serde(default)]
    set: Values,
    /// For one box each, over the shared value.
    #[serde(default)]
    boxes: BTreeMap<String, Values>,
    /// Who decided each value, by box, the shared ones under "".
    #[serde(default)]
    by: BTreeMap<String, BTreeMap<String, String>>,
}

/// One change from the page: values to set, and options to stop deciding.
#[derive(Debug, Default, Deserialize)]
pub(super) struct Change {
    #[serde(default)]
    set: Values,
    #[serde(default)]
    clear: Vec<String>,
}

impl Settings {
    /// Take `change` over for every box, or for the box `only`. `known` is
    /// the options the boxes offered.
    ///
    /// # Errors
    /// The sentence for the page, and nothing changes.
    pub(super) fn change(
        &mut self,
        only: Option<&str>,
        change: Change,
        known: &[Value],
        who: &str,
    ) -> Result<(), String> {
        if change.set.is_empty() && change.clear.is_empty() {
            return Err("nothing to change".to_string());
        }
        for (name, raw) in &change.set {
            Self::check(only, name, raw.as_deref(), known)?;
        }
        let values = match only {
            Some(id) => self.boxes.entry(id.to_string()).or_default(),
            None => &mut self.set,
        };
        let by = self.by.entry(only.unwrap_or_default().to_string());
        let by = by.or_default();
        for name in &change.clear {
            values.remove(name);
            by.remove(name);
        }
        by.extend(
            change
                .set
                .keys()
                .map(|name| (name.clone(), who.to_string())),
        );
        values.extend(change.set);
        self.boxes.retain(|_, values| !values.is_empty());
        self.by.retain(|_, names| !names.is_empty());
        Ok(())
    }

    /// The box checks the literal against its kind; this only keeps out what
    /// no box could take.
    fn check(
        only: Option<&str>,
        name: &str,
        raw: Option<&str>,
        known: &[Value],
    ) -> Result<(), String> {
        let Some(option) = known.iter().find(|option| option["name"] == name) else {
            return Err(format!("no box joined to this gateway has losos.{name}"));
        };
        if only.is_none() && option["perBox"] == true {
            return Err(format!("losos.{name} is set on each box by itself"));
        }
        let long = raw.is_some_and(|raw| raw.len() > Limit::LiteralBytes as usize);
        if long || raw.is_some_and(|raw| raw.contains(['\n', '\r'])) {
            return Err(format!("losos.{name} must be one short line"));
        }
        Ok(())
    }

    /// What the box `id` should have: its own value, else the shared one.
    /// `None` for an option nobody decided.
    pub(super) fn wanted(&self, id: &str, name: &str) -> Option<&Option<String>> {
        let own = self.boxes.get(id).and_then(|values| values.get(name));
        own.or_else(|| self.set.get(name))
    }

    /// Who decided the value [`Self::wanted`] gives for each of `names`.
    pub(super) fn deciders(&self, id: &str, names: &Map<String, Value>) -> Map<String, Value> {
        let decider = |name: &String| {
            let own = self.boxes.get(id).is_some_and(|set| set.contains_key(name));
            let who = self.by.get(if own { id } else { "" })?.get(name)?;
            Some((name.clone(), Value::from(who.as_str())))
        };
        names.keys().filter_map(decider).collect()
    }

    /// The changes that bring the box `id` in step, from the options it
    /// answered with. An option the box does not have is not one of them: an
    /// older box takes what it knows.
    pub(super) fn behind(&self, id: &str, options: &[Value]) -> Map<String, Value> {
        options
            .iter()
            .filter_map(|option| {
                let name = option["name"].as_str()?;
                let wanted = self.wanted(id, name)?.as_deref();
                (option["set"].as_str() != wanted)
                    .then(|| (name.to_string(), wanted.map_or(Value::Null, Value::from)))
            })
            .collect()
    }

    /// The options as the page draws them for every box. `set` is the shared
    /// value, or what the boxes agree on; `decided` says which, and `mixed`
    /// that they do not agree.
    pub(super) fn shared_rows(&self, docs: &[&[Value]]) -> Vec<Value> {
        Self::union(docs)
            .into_iter()
            .map(|option| {
                let name = option["name"].as_str().unwrap_or_default().to_string();
                let found: BTreeSet<Option<&str>> = docs
                    .iter()
                    .flat_map(|doc| doc.iter())
                    .filter(|other| other["name"] == *name)
                    .map(|other| other["set"].as_str())
                    .collect();
                let decided = self.set.get(&name).map(Option::as_deref);
                let mixed = decided.is_none() && found.len() > 1;
                let agreed = found.into_iter().next().flatten().filter(|_| !mixed);
                Self::row(&option, decided.is_some(), decided.unwrap_or(agreed), mixed)
            })
            .collect()
    }

    /// The options as the page draws them for the box `id`. `decided` marks
    /// the ones set for this box alone.
    pub(super) fn own_rows(&self, id: &str, options: &[Value]) -> Vec<Value> {
        options
            .iter()
            .map(|option| {
                let name = option["name"].as_str().unwrap_or_default();
                let own = self.boxes.get(id).and_then(|values| values.get(name));
                let wanted = self.wanted(id, name).map(Option::as_deref);
                let shown = wanted.unwrap_or(option["set"].as_str());
                Self::row(option, own.is_some(), shown, false)
            })
            .collect()
    }

    fn row(option: &Value, decided: bool, set: Option<&str>, mixed: bool) -> Value {
        let mut row = option.clone();
        row["set"] = set.map_or(Value::Null, Value::from);
        row["decided"] = Value::Bool(decided);
        row["mixed"] = Value::Bool(mixed);
        row
    }

    /// Every option any of the boxes has, once.
    pub(super) fn union(docs: &[&[Value]]) -> Vec<Value> {
        let mut names = BTreeSet::new();
        docs.iter()
            .flat_map(|doc| doc.iter())
            .filter(|option| names.insert(option["name"].as_str().unwrap_or_default()))
            .cloned()
            .collect()
    }

    /// Whether the box `id` has values of its own.
    pub(super) fn has_own(&self, id: &str) -> bool {
        self.boxes.contains_key(id)
    }
}

#[cfg(test)]
mod tests;
