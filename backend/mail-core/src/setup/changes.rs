//! What one entry of the plan asks of the server, given what it has.

use alloc::{format, string::String, vec::Vec};

use serde_json::{Map, Value};

use super::{Entry, Found};

/// The three parts of a `<type>/set`.
#[derive(Default)]
struct Changes {
    create: Map<String, Value>,
    update: Map<String, Value>,
    destroy: Vec<Value>,
}

impl Changes {
    /// The properties of `wanted` that `current` does not already have, as
    /// a patch. `None` when there is nothing to change.
    fn differs(current: &Value, wanted: &Value) -> Option<Value> {
        let patch: Map<String, Value> = wanted
            .as_object()?
            .iter()
            .filter(|(k, v)| current.get(k.as_str()) != Some(v))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        (!patch.is_empty()).then_some(Value::Object(patch))
    }

    fn singleton(entry: &Entry, existing: &[Value], found: &Found) -> Result<Changes, String> {
        let mut changes = Changes::default();
        let wanted = found.resolve(entry.value().as_ref().unwrap_or(&Value::Null))?;
        if let Some(current) = existing.first() {
            if let Some(patch) = Self::differs(current, &wanted) {
                changes.update.insert(Entry::singleton_id().into(), patch);
            }
        } else {
            changes.create.insert("s".into(), wanted);
        }
        Ok(changes)
    }

    fn all(all: &Value, existing: &[Value], found: &Found) -> Result<Changes, String> {
        let mut changes = Changes::default();
        let wanted = found.resolve(all)?;
        for current in existing {
            let id = Entry::id_of(current)?;
            if let Some(patch) = Self::differs(current, &wanted) {
                changes.update.insert(id, patch);
            }
        }
        Ok(changes)
    }

    fn items(entry: &Entry, existing: &[Value], found: &Found) -> Result<Changes, String> {
        let mut changes = Changes::default();
        let key = entry.key().as_deref().unwrap_or_default();
        let mut named = Vec::new();
        for (n, item) in entry.items().iter().enumerate() {
            let wanted = found.resolve(item)?;
            let name = &wanted[key];
            named.push(name.clone());
            if let Some(current) = existing.iter().find(|have| have.get(key) == Some(name)) {
                if let Some(patch) = Self::differs(current, &wanted) {
                    changes.update.insert(Entry::id_of(current)?, patch);
                }
            } else {
                changes.create.insert(format!("i{n}"), wanted);
            }
        }
        if entry.only() {
            for current in existing {
                let name = current.get(key).cloned().unwrap_or(Value::Null);
                if !named.contains(&name) {
                    changes.destroy.push(Value::String(Entry::id_of(current)?));
                }
            }
        }
        Ok(changes)
    }

    fn args(self) -> Option<Value> {
        let mut args = Map::new();
        if !self.create.is_empty() {
            args.insert("create".into(), Value::Object(self.create));
        }
        if !self.update.is_empty() {
            args.insert("update".into(), Value::Object(self.update));
        }
        if !self.destroy.is_empty() {
            args.insert("destroy".into(), Value::Array(self.destroy));
        }
        (!args.is_empty()).then_some(Value::Object(args))
    }
}

impl Entry {
    /// The arguments of the `<type>/set` that brings the `existing` objects
    /// in line, or `None` when nothing differs.
    /// # Errors
    /// When the entry does not match the server's objects.
    pub fn set_args(&self, existing: &[Value], found: &Found) -> Result<Option<Value>, String> {
        let changes = if self.singleton() {
            Changes::singleton(self, existing, found)?
        } else if let Some(all) = self.all() {
            Changes::all(all, existing, found)?
        } else {
            Changes::items(self, existing, found)?
        };
        Ok(changes.args())
    }
}
